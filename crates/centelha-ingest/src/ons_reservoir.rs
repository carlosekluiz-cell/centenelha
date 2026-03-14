use anyhow::Result;
use chrono::{NaiveDateTime, TimeZone, Utc};
use shared_ingest::ckan::CkanClient;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

const ONS_RESERVOIR_DATASET: &str = "reservatorios";
const PAGE_SIZE: u32 = 32_000;

pub async fn ingest(pool: &PgPool, ckan: &CkanClient) -> Result<usize> {
    info!("Starting ONS reservoir levels ingestion");

    let package = ckan.package_show(ONS_RESERVOIR_DATASET).await?;

    let resource = package
        .resources
        .iter()
        .find(|r| {
            r.format
                .as_deref()
                .map(|f| f.to_uppercase() == "CSV")
                .unwrap_or(false)
        })
        .or_else(|| package.resources.first())
        .ok_or_else(|| anyhow::anyhow!("No resources found in ONS reservoir dataset"))?;

    let records = if let Some(url) = resource.url.as_deref() {
        let csv_bytes = ckan.download_csv(url).await?;
        parse_reservoir_csv(&csv_bytes)?
    } else {
        let raw = ckan
            .datastore_search_all(&resource.id, None, PAGE_SIZE)
            .await?;
        parse_reservoir_json(&raw)
    };

    info!(total = records.len(), "Parsed ONS reservoir records");

    let mut count = 0usize;

    for rec in &records {
        // Ensure the reservoir exists
        sqlx::query(
            r#"INSERT INTO centelha.reservoirs (ons_code, name, basin, subsystem)
               VALUES ($1, $2, $3, $4)
               ON CONFLICT (ons_code) DO NOTHING"#,
        )
        .bind(&rec.ons_code)
        .bind(&rec.name)
        .bind(&rec.basin)
        .bind(&rec.subsystem)
        .execute(pool)
        .await?;

        // Insert level data
        let result = sqlx::query(
            r#"INSERT INTO centelha.reservoir_levels
               (ts, reservoir_id, stored_energy_pct, stored_volume_hm3, inflow_m3s, outflow_m3s, spill_m3s)
               VALUES (
                   $1,
                   (SELECT id FROM centelha.reservoirs WHERE ons_code = $2),
                   $3, $4, $5, $6, $7
               )
               ON CONFLICT DO NOTHING"#,
        )
        .bind(rec.ts)
        .bind(&rec.ons_code)
        .bind(rec.stored_energy_pct)
        .bind(rec.stored_volume_hm3)
        .bind(rec.inflow_m3s)
        .bind(rec.outflow_m3s)
        .bind(rec.spill_m3s)
        .execute(pool)
        .await;

        match result {
            Ok(_) => count += 1,
            Err(e) => warn!(ons_code = %rec.ons_code, error = %e, "Failed to insert reservoir level"),
        }
    }

    info!(count, "ONS reservoir ingestion complete");
    Ok(count)
}

struct ReservoirRecord {
    ts: chrono::DateTime<Utc>,
    ons_code: String,
    name: String,
    basin: Option<String>,
    subsystem: Option<String>,
    stored_energy_pct: Option<f64>,
    stored_volume_hm3: Option<f64>,
    inflow_m3s: Option<f64>,
    outflow_m3s: Option<f64>,
    spill_m3s: Option<f64>,
}

fn parse_reservoir_csv(data: &[u8]) -> Result<Vec<ReservoirRecord>> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(true)
        .from_reader(data);

    let headers = reader.headers()?.clone();
    let idx = |name: &str| headers.iter().position(|h| h.trim().eq_ignore_ascii_case(name));

    let idx_ts = idx("din_instante").or_else(|| idx("data"));
    let idx_code = idx("cod_reservatorio").or_else(|| idx("codigo"));
    let idx_name = idx("nom_reservatorio").or_else(|| idx("nome"));
    let idx_basin = idx("nom_bacia").or_else(|| idx("bacia"));
    let idx_sub = idx("id_subsistema").or_else(|| idx("subsistema"));
    let idx_stored_pct = idx("val_energia_armazenada_pct").or_else(|| idx("ear_pct"));
    let idx_volume = idx("val_volume_util_hm3").or_else(|| idx("volume_hm3"));
    let idx_inflow = idx("val_vazao_natural").or_else(|| idx("vazao_natural"));
    let idx_outflow = idx("val_vazao_defluente").or_else(|| idx("vazao_defluente"));
    let idx_spill = idx("val_vazao_vertida").or_else(|| idx("vazao_vertida"));

    let mut records = Vec::new();

    for result in reader.records() {
        let row = match result {
            Ok(r) => r,
            Err(_) => continue,
        };

        let get = |i: Option<usize>| -> Option<String> {
            i.and_then(|idx| row.get(idx)).map(|s| s.trim().to_string())
        };
        let get_num = |i: Option<usize>| -> Option<f64> {
            get(i).and_then(|s| normalize_brazilian_decimal(&s).parse().ok())
        };

        let ts_str = match get(idx_ts) {
            Some(s) => s,
            None => continue,
        };
        let ons_code = match get(idx_code) {
            Some(s) if !s.is_empty() => s,
            _ => continue,
        };

        let ts = match parse_timestamp(&ts_str) {
            Some(t) => t,
            None => continue,
        };

        records.push(ReservoirRecord {
            ts,
            ons_code,
            name: get(idx_name).unwrap_or_default(),
            basin: get(idx_basin),
            subsystem: get(idx_sub),
            stored_energy_pct: get_num(idx_stored_pct),
            stored_volume_hm3: get_num(idx_volume),
            inflow_m3s: get_num(idx_inflow),
            outflow_m3s: get_num(idx_outflow),
            spill_m3s: get_num(idx_spill),
        });
    }

    Ok(records)
}

fn parse_reservoir_json(raw: &[serde_json::Value]) -> Vec<ReservoirRecord> {
    raw.iter()
        .filter_map(|r| {
            let ts_str = r.get("din_instante").or_else(|| r.get("data")).and_then(|v| v.as_str())?;
            let ts = parse_timestamp(ts_str)?;
            let ons_code = r.get("cod_reservatorio").or_else(|| r.get("codigo")).and_then(|v| match v {
                serde_json::Value::String(s) => Some(s.clone()),
                serde_json::Value::Number(n) => Some(n.to_string()),
                _ => None,
            })?;

            let get_num = |key: &str| -> Option<f64> {
                r.get(key).and_then(|v| match v {
                    serde_json::Value::Number(n) => n.as_f64(),
                    serde_json::Value::String(s) => normalize_brazilian_decimal(s).parse().ok(),
                    _ => None,
                })
            };
            let get_str = |key: &str| -> Option<String> {
                r.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
            };

            Some(ReservoirRecord {
                ts,
                ons_code,
                name: get_str("nom_reservatorio").or_else(|| get_str("nome")).unwrap_or_default(),
                basin: get_str("nom_bacia").or_else(|| get_str("bacia")),
                subsystem: get_str("id_subsistema").or_else(|| get_str("subsistema")),
                stored_energy_pct: get_num("val_energia_armazenada_pct").or_else(|| get_num("ear_pct")),
                stored_volume_hm3: get_num("val_volume_util_hm3").or_else(|| get_num("volume_hm3")),
                inflow_m3s: get_num("val_vazao_natural").or_else(|| get_num("vazao_natural")),
                outflow_m3s: get_num("val_vazao_defluente"),
                spill_m3s: get_num("val_vazao_vertida"),
            })
        })
        .collect()
}

fn parse_timestamp(s: &str) -> Option<chrono::DateTime<Utc>> {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%d %H:%M:%S") {
        let brt = chrono::FixedOffset::west_opt(3 * 3600)?;
        return brt.from_local_datetime(&naive).single().map(|dt| dt.with_timezone(&Utc));
    }
    if let Ok(date) = chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d") {
        return Some(date.and_hms_opt(0, 0, 0)?.and_utc());
    }
    None
}

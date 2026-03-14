use anyhow::Result;
use chrono::{NaiveDateTime, TimeZone, Utc};
use shared_ingest::ckan::CkanClient;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

const ONS_GENERATION_DATASET: &str = "geracao-de-energia";
const PAGE_SIZE: u32 = 32_000;

pub async fn ingest(pool: &PgPool, ckan: &CkanClient) -> Result<usize> {
    info!("Starting ONS generation ingestion");

    let package = ckan.package_show(ONS_GENERATION_DATASET).await?;

    // Prefer CSV resource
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
        .ok_or_else(|| anyhow::anyhow!("No resources found in ONS generation dataset"))?;

    let csv_url = resource.url.as_deref();

    let records = if let Some(url) = csv_url {
        // Try bulk CSV download
        let csv_bytes = ckan.download_csv(url).await?;
        parse_generation_csv(&csv_bytes)?
    } else {
        // Fall back to datastore API
        let raw = ckan
            .datastore_search_all(&resource.id, None, PAGE_SIZE)
            .await?;
        parse_generation_json(&raw)
    };

    info!(total = records.len(), "Parsed ONS generation records");

    let mut count = 0usize;
    let batch_size = 5000;

    for chunk in records.chunks(batch_size) {
        let mut values = Vec::with_capacity(chunk.len());

        for rec in chunk {
            values.push(format!(
                "('{}','{}',{},{},{},{},{},{})",
                rec.ts.format("%Y-%m-%dT%H:%M:%SZ"),
                rec.subsystem.replace('\'', "''"),
                opt_f64(rec.hydro_mw),
                opt_f64(rec.thermal_mw),
                opt_f64(rec.wind_mw),
                opt_f64(rec.solar_mw),
                opt_f64(rec.nuclear_mw),
                opt_f64(rec.import_mw),
            ));
        }

        let sql = format!(
            r#"INSERT INTO centelha.ons_generation
               (ts, subsystem, hydro_mw, thermal_mw, wind_mw, solar_mw, nuclear_mw, import_mw)
               VALUES {}
               ON CONFLICT DO NOTHING"#,
            values.join(",")
        );

        match sqlx::query(&sql).execute(pool).await {
            Ok(r) => count += r.rows_affected() as usize,
            Err(e) => warn!(error = %e, "Failed to insert generation batch"),
        }
    }

    info!(count, "ONS generation ingestion complete");
    Ok(count)
}

struct GenRecord {
    ts: chrono::DateTime<Utc>,
    subsystem: String,
    hydro_mw: Option<f64>,
    thermal_mw: Option<f64>,
    wind_mw: Option<f64>,
    solar_mw: Option<f64>,
    nuclear_mw: Option<f64>,
    import_mw: Option<f64>,
}

fn parse_generation_csv(data: &[u8]) -> Result<Vec<GenRecord>> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(true)
        .from_reader(data);

    let headers = reader.headers()?.clone();
    let idx = |name: &str| headers.iter().position(|h| h.trim().eq_ignore_ascii_case(name));

    let idx_ts = idx("data").or_else(|| idx("din_instante")).or_else(|| idx("Data"));
    let idx_sub = idx("subsistema").or_else(|| idx("id_subsistema")).or_else(|| idx("Subsistema"));
    let idx_hydro = idx("hidraulica").or_else(|| idx("val_geracao_hidraulica"));
    let idx_thermal = idx("termica").or_else(|| idx("val_geracao_termica"));
    let idx_wind = idx("eolica").or_else(|| idx("val_geracao_eolica"));
    let idx_solar = idx("solar").or_else(|| idx("val_geracao_solar"));
    let idx_nuclear = idx("nuclear").or_else(|| idx("val_geracao_nuclear"));
    let idx_import = idx("importacao").or_else(|| idx("val_importacao"));

    let mut records = Vec::new();

    for result in reader.records() {
        let row = match result {
            Ok(r) => r,
            Err(_) => continue,
        };

        let get = |i: Option<usize>| -> Option<String> {
            i.and_then(|idx| row.get(idx)).map(|s| s.trim().to_string())
        };

        let ts_str = match get(idx_ts) {
            Some(s) => s,
            None => continue,
        };
        let subsystem = match get(idx_sub) {
            Some(s) => s,
            None => continue,
        };

        let ts = match parse_brt_timestamp(&ts_str) {
            Some(t) => t,
            None => continue,
        };

        let parse_num = |s: Option<String>| -> Option<f64> {
            s.and_then(|v| normalize_brazilian_decimal(&v).parse().ok())
        };

        records.push(GenRecord {
            ts,
            subsystem,
            hydro_mw: parse_num(get(idx_hydro)),
            thermal_mw: parse_num(get(idx_thermal)),
            wind_mw: parse_num(get(idx_wind)),
            solar_mw: parse_num(get(idx_solar)),
            nuclear_mw: parse_num(get(idx_nuclear)),
            import_mw: parse_num(get(idx_import)),
        });
    }

    Ok(records)
}

fn parse_generation_json(raw: &[serde_json::Value]) -> Vec<GenRecord> {
    raw.iter()
        .filter_map(|r| {
            let ts_str = r
                .get("din_instante")
                .or_else(|| r.get("data"))
                .and_then(|v| v.as_str())?;
            let ts = parse_brt_timestamp(ts_str)?;
            let subsystem = r
                .get("id_subsistema")
                .or_else(|| r.get("subsistema"))
                .and_then(|v| v.as_str())?
                .to_string();

            let get_num = |key: &str| -> Option<f64> {
                r.get(key).and_then(|v| match v {
                    serde_json::Value::Number(n) => n.as_f64(),
                    serde_json::Value::String(s) => {
                        normalize_brazilian_decimal(s).parse().ok()
                    }
                    _ => None,
                })
            };

            Some(GenRecord {
                ts,
                subsystem,
                hydro_mw: get_num("val_geracao_hidraulica").or_else(|| get_num("hidraulica")),
                thermal_mw: get_num("val_geracao_termica").or_else(|| get_num("termica")),
                wind_mw: get_num("val_geracao_eolica").or_else(|| get_num("eolica")),
                solar_mw: get_num("val_geracao_solar").or_else(|| get_num("solar")),
                nuclear_mw: get_num("val_geracao_nuclear").or_else(|| get_num("nuclear")),
                import_mw: get_num("val_importacao").or_else(|| get_num("importacao")),
            })
        })
        .collect()
}

/// Parse BRT timestamps to UTC. Brazil is UTC-3.
fn parse_brt_timestamp(s: &str) -> Option<chrono::DateTime<Utc>> {
    // Try ISO format
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    // Try "yyyy-mm-dd HH:MM:SS" (assume BRT = UTC-3)
    if let Ok(naive) = NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%d %H:%M:%S") {
        let brt = chrono::FixedOffset::west_opt(3 * 3600)?;
        return brt.from_local_datetime(&naive).single().map(|dt| dt.with_timezone(&Utc));
    }
    // Try "dd/mm/yyyy HH:MM"
    if let Ok(naive) = NaiveDateTime::parse_from_str(s.trim(), "%d/%m/%Y %H:%M") {
        let brt = chrono::FixedOffset::west_opt(3 * 3600)?;
        return brt.from_local_datetime(&naive).single().map(|dt| dt.with_timezone(&Utc));
    }
    // Try just date
    if let Ok(date) = chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d") {
        return Some(date.and_hms_opt(0, 0, 0)?.and_utc());
    }
    None
}

fn opt_f64(v: Option<f64>) -> String {
    v.map(|f| f.to_string()).unwrap_or_else(|| "NULL".to_string())
}

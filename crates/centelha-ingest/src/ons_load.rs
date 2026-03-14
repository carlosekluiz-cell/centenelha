use anyhow::Result;
use chrono::{NaiveDateTime, TimeZone, Utc};
use shared_ingest::ckan::CkanClient;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

const ONS_LOAD_DATASET: &str = "carga-de-energia";
const PAGE_SIZE: u32 = 32_000;

pub async fn ingest(pool: &PgPool, ckan: &CkanClient) -> Result<usize> {
    info!("Starting ONS load/demand ingestion");

    let package = ckan.package_show(ONS_LOAD_DATASET).await?;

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
        .ok_or_else(|| anyhow::anyhow!("No resources found in ONS load dataset"))?;

    let records = if let Some(url) = resource.url.as_deref() {
        let csv_bytes = ckan.download_csv(url).await?;
        parse_load_csv(&csv_bytes)?
    } else {
        let raw = ckan
            .datastore_search_all(&resource.id, None, PAGE_SIZE)
            .await?;
        parse_load_json(&raw)
    };

    info!(total = records.len(), "Parsed ONS load records");

    let mut count = 0usize;
    let batch_size = 5000;

    for chunk in records.chunks(batch_size) {
        let mut values = Vec::with_capacity(chunk.len());

        for rec in chunk {
            values.push(format!(
                "('{}','{}',{},{})",
                rec.ts.format("%Y-%m-%dT%H:%M:%SZ"),
                rec.subsystem.replace('\'', "''"),
                rec.load_mw,
                rec.load_verified_mw
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "NULL".to_string()),
            ));
        }

        let sql = format!(
            r#"INSERT INTO centelha.ons_load
               (ts, subsystem, load_mw, load_verified_mw)
               VALUES {}
               ON CONFLICT DO NOTHING"#,
            values.join(",")
        );

        match sqlx::query(&sql).execute(pool).await {
            Ok(r) => count += r.rows_affected() as usize,
            Err(e) => warn!(error = %e, "Failed to insert load batch"),
        }
    }

    info!(count, "ONS load ingestion complete");
    Ok(count)
}

struct LoadRecord {
    ts: chrono::DateTime<Utc>,
    subsystem: String,
    load_mw: f64,
    load_verified_mw: Option<f64>,
}

fn parse_load_csv(data: &[u8]) -> Result<Vec<LoadRecord>> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(true)
        .from_reader(data);

    let headers = reader.headers()?.clone();
    let idx = |name: &str| headers.iter().position(|h| h.trim().eq_ignore_ascii_case(name));

    let idx_ts = idx("din_instante").or_else(|| idx("data"));
    let idx_sub = idx("id_subsistema").or_else(|| idx("subsistema"));
    let idx_load = idx("val_carga").or_else(|| idx("carga"));
    let idx_verified = idx("val_carga_verificada").or_else(|| idx("carga_verificada"));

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
        let load_str = match get(idx_load) {
            Some(s) => s,
            None => continue,
        };

        let ts = match parse_brt_timestamp(&ts_str) {
            Some(t) => t,
            None => continue,
        };
        let load_mw = match normalize_brazilian_decimal(&load_str).parse::<f64>() {
            Ok(v) => v,
            Err(_) => continue,
        };
        let load_verified_mw = get(idx_verified)
            .and_then(|s| normalize_brazilian_decimal(&s).parse().ok());

        records.push(LoadRecord {
            ts,
            subsystem,
            load_mw,
            load_verified_mw,
        });
    }

    Ok(records)
}

fn parse_load_json(raw: &[serde_json::Value]) -> Vec<LoadRecord> {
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
            let load_mw = get_num(r, "val_carga").or_else(|| get_num(r, "carga"))?;
            let load_verified_mw =
                get_num(r, "val_carga_verificada").or_else(|| get_num(r, "carga_verificada"));

            Some(LoadRecord {
                ts,
                subsystem,
                load_mw,
                load_verified_mw,
            })
        })
        .collect()
}

fn get_num(r: &serde_json::Value, key: &str) -> Option<f64> {
    r.get(key).and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => normalize_brazilian_decimal(s).parse().ok(),
        _ => None,
    })
}

fn parse_brt_timestamp(s: &str) -> Option<chrono::DateTime<Utc>> {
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

use anyhow::Result;
use chrono::{NaiveDateTime, TimeZone, Utc};
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

const PLD_RESOURCE_ID: &str = "pld-horario";

pub async fn ingest(pool: &PgPool, ccee_api_base: &str) -> Result<usize> {
    info!("Starting CCEE PLD price ingestion");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;

    // CCEE uses CKAN-style API
    let mut all_records = Vec::new();
    let mut offset: u32 = 0;
    let page_size: u32 = 32_000;

    loop {
        let url = format!(
            "{}/api/3/action/datastore_search?resource_id={}&limit={}&offset={}",
            ccee_api_base.trim_end_matches('/'),
            PLD_RESOURCE_ID,
            page_size,
            offset
        );

        let resp = client.get(&url).send().await;
        let resp = match resp {
            Ok(r) => r,
            Err(e) => {
                warn!(error = %e, "CCEE API request failed, retrying...");
                // Retry once
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                match client.get(&url).send().await {
                    Ok(r) => r,
                    Err(e2) => {
                        warn!(error = %e2, "CCEE API retry also failed");
                        break;
                    }
                }
            }
        };

        let body: serde_json::Value = resp.json().await?;
        let records = body
            .get("result")
            .and_then(|r| r.get("records"))
            .and_then(|r| r.as_array())
            .cloned()
            .unwrap_or_default();

        let fetched = records.len();
        all_records.extend(records);

        if (fetched as u32) < page_size {
            break;
        }
        offset += page_size;
    }

    info!(total = all_records.len(), "Fetched CCEE PLD records");

    let mut count = 0usize;
    let batch_size = 5000;

    for chunk in all_records.chunks(batch_size) {
        let mut values = Vec::with_capacity(chunk.len());

        for record in chunk {
            let ts_str = get_str(record, "din_instante")
                .or_else(|| get_str(record, "data"))
                .or_else(|| get_str(record, "Data"));
            let subsystem = get_str(record, "id_subsistema")
                .or_else(|| get_str(record, "subsistema"))
                .or_else(|| get_str(record, "Subsistema"));

            let ts = ts_str.as_deref().and_then(parse_timestamp);
            let sub = match subsystem {
                Some(s) => s,
                None => continue,
            };
            let ts = match ts {
                Some(t) => t,
                None => continue,
            };

            let pld = get_num(record, "val_pld")
                .or_else(|| get_num(record, "PLD"))
                .or_else(|| get_num(record, "pld_brl_mwh"));
            let cmo = get_num(record, "val_cmo")
                .or_else(|| get_num(record, "CMO"));
            let floor = get_num(record, "val_piso")
                .or_else(|| get_num(record, "preco_minimo"));
            let cap = get_num(record, "val_teto")
                .or_else(|| get_num(record, "preco_maximo"));

            values.push(format!(
                "('{}','{}',{},{},{},{},'ccee')",
                ts.format("%Y-%m-%dT%H:%M:%SZ"),
                sub.replace('\'', "''"),
                opt_f64(pld),
                opt_f64(cmo),
                opt_f64(floor),
                opt_f64(cap),
            ));
        }

        if values.is_empty() {
            continue;
        }

        let sql = format!(
            r#"INSERT INTO centelha.energy_prices
               (ts, subsystem, pld_brl_mwh, cmo_brl_mwh, price_floor, price_cap, source)
               VALUES {}
               ON CONFLICT DO NOTHING"#,
            values.join(",")
        );

        match sqlx::query(&sql).execute(pool).await {
            Ok(r) => count += r.rows_affected() as usize,
            Err(e) => warn!(error = %e, "Failed to insert PLD batch"),
        }
    }

    info!(count, "CCEE PLD ingestion complete");
    Ok(count)
}

fn get_str(record: &serde_json::Value, key: &str) -> Option<String> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    })
}

fn get_num(record: &serde_json::Value, key: &str) -> Option<f64> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => normalize_brazilian_decimal(s.trim()).parse().ok(),
        _ => None,
    })
}

fn opt_f64(v: Option<f64>) -> String {
    v.map(|f| f.to_string()).unwrap_or_else(|| "NULL".to_string())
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

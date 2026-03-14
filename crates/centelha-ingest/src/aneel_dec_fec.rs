use anyhow::Result;
use shared_ingest::ckan::CkanClient;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

const DEC_FEC_DATASET: &str = "dec-fec-indicadores-de-continuidade";
const PAGE_SIZE: u32 = 32_000;

pub async fn ingest(pool: &PgPool, ckan: &CkanClient) -> Result<usize> {
    info!("Starting ANEEL DEC/FEC ingestion");

    let package = ckan.package_show(DEC_FEC_DATASET).await?;

    let resource = package
        .resources
        .first()
        .ok_or_else(|| anyhow::anyhow!("No resources found in DEC/FEC dataset"))?;

    let records = ckan
        .datastore_search_all(&resource.id, None, PAGE_SIZE)
        .await?;
    info!(total = records.len(), "Fetched DEC/FEC records");

    let mut count = 0usize;

    for record in &records {
        let distribuidora = json_str(record, "NomDistribuidora")
            .or_else(|| json_str(record, "Distribuidora"))
            .unwrap_or_default();
        let periodo = json_str(record, "DthReferencia")
            .or_else(|| json_str(record, "Periodo"))
            .or_else(|| json_str(record, "AnoReferencia"))
            .unwrap_or_default();

        let dec_hours = json_num(record, "VlrDEC")
            .or_else(|| json_num(record, "DEC"));
        let fec_count = json_num(record, "VlrFEC")
            .or_else(|| json_num(record, "FEC"));
        let dec_target = json_num(record, "VlrDECLimite")
            .or_else(|| json_num(record, "DECLimite"));
        let fec_target = json_num(record, "VlrFECLimite")
            .or_else(|| json_num(record, "FECLimite"));
        let consumers = json_int(record, "QtdConsumidores")
            .or_else(|| json_int(record, "NumConsumidores"));

        // Parse period to timestamp (first of month)
        let ts = parse_period_to_date(&periodo);
        if ts.is_none() {
            continue;
        }

        let result = sqlx::query(
            r#"INSERT INTO centelha.outage_indicators
               (ts, concession_id, dec_hours, fec_count, dec_target, fec_target, consumers_affected)
               VALUES (
                   $1,
                   (SELECT id FROM centelha.distribution_concessions
                    WHERE name ILIKE $2 OR trading_name ILIKE $2 LIMIT 1),
                   $3, $4, $5, $6, $7
               )
               ON CONFLICT DO NOTHING"#,
        )
        .bind(ts)
        .bind(format!("%{}%", distribuidora))
        .bind(dec_hours)
        .bind(fec_count)
        .bind(dec_target)
        .bind(fec_target)
        .bind(consumers)
        .execute(pool)
        .await;

        match result {
            Ok(_) => count += 1,
            Err(e) => warn!(distribuidora, error = %e, "Failed to insert DEC/FEC"),
        }
    }

    info!(count, "ANEEL DEC/FEC ingestion complete");
    Ok(count)
}

fn json_str(record: &serde_json::Value, key: &str) -> Option<String> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    })
}

fn json_num(record: &serde_json::Value, key: &str) -> Option<f64> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => {
            normalize_brazilian_decimal(s.trim()).parse().ok()
        }
        _ => None,
    })
}

fn json_int(record: &serde_json::Value, key: &str) -> Option<i32> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_i64().map(|i| i as i32),
        serde_json::Value::String(s) => s.trim().replace('.', "").parse().ok(),
        _ => None,
    })
}

/// Parse period strings like "2024-01", "01/2024", "2024-01-01", etc.
fn parse_period_to_date(s: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    let trimmed = s.trim();

    // yyyy-mm-dd
    if let Ok(d) = chrono::NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        return Some(d.and_hms_opt(0, 0, 0)?.and_utc());
    }

    // yyyy-mm
    if trimmed.len() == 7 && trimmed.contains('-') {
        let parts: Vec<&str> = trimmed.split('-').collect();
        if parts.len() == 2 {
            let year: i32 = parts[0].parse().ok()?;
            let month: u32 = parts[1].parse().ok()?;
            let d = chrono::NaiveDate::from_ymd_opt(year, month, 1)?;
            return Some(d.and_hms_opt(0, 0, 0)?.and_utc());
        }
    }

    // mm/yyyy
    if trimmed.len() == 7 && trimmed.contains('/') {
        let parts: Vec<&str> = trimmed.split('/').collect();
        if parts.len() == 2 {
            let month: u32 = parts[0].parse().ok()?;
            let year: i32 = parts[1].parse().ok()?;
            let d = chrono::NaiveDate::from_ymd_opt(year, month, 1)?;
            return Some(d.and_hms_opt(0, 0, 0)?.and_utc());
        }
    }

    // Just a year
    if trimmed.len() == 4 {
        let year: i32 = trimmed.parse().ok()?;
        let d = chrono::NaiveDate::from_ymd_opt(year, 1, 1)?;
        return Some(d.and_hms_opt(0, 0, 0)?.and_utc());
    }

    None
}

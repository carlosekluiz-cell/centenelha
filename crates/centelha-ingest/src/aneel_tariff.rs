use anyhow::Result;
use shared_ingest::ckan::CkanClient;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

const TARIFF_DATASET: &str = "tarifas-de-energia-eletrica";
const PAGE_SIZE: u32 = 32_000;

pub async fn ingest(pool: &PgPool, ckan: &CkanClient) -> Result<usize> {
    info!("Starting ANEEL tariff ingestion");

    let package = ckan.package_show(TARIFF_DATASET).await?;

    let resource = package
        .resources
        .first()
        .ok_or_else(|| anyhow::anyhow!("No resources found in tariff dataset"))?;

    let records = ckan
        .datastore_search_all(&resource.id, None, PAGE_SIZE)
        .await?;
    info!(total = records.len(), "Fetched tariff records");

    let mut count = 0usize;

    for record in &records {
        let distribuidora = json_str(record, "NomDistribuidora")
            .or_else(|| json_str(record, "Distribuidora"))
            .unwrap_or_default();
        let classe = json_str(record, "DscClasseConsumo")
            .or_else(|| json_str(record, "ClasseConsumo"));
        let subgrupo = json_str(record, "DscSubGrupo")
            .or_else(|| json_str(record, "SubGrupo"));
        let data_str = json_str(record, "DthInicioVigencia")
            .or_else(|| json_str(record, "DataVigencia"))
            .unwrap_or_default();

        let effective_date = parse_date(&data_str);
        if effective_date.is_none() {
            continue;
        }

        let tariff_energy = json_num(record, "VlrTUSD")
            .or_else(|| json_num(record, "TUSD"));
        let tariff_tusd = json_num(record, "VlrTE")
            .or_else(|| json_num(record, "TE"));
        let tariff_demand = json_num(record, "VlrDemanda");
        let tariff_peak = json_num(record, "VlrPonta");
        let tariff_offpeak = json_num(record, "VlrForaPonta");
        let bandeira_verde = json_num(record, "VlrBandeiraVerde");
        let bandeira_amarela = json_num(record, "VlrBandeiraAmarela");
        let bandeira_vermelha1 = json_num(record, "VlrBandeiraVermelha1");
        let bandeira_vermelha2 = json_num(record, "VlrBandeiraVermelha2");

        let result = sqlx::query(
            r#"INSERT INTO centelha.tariff_structure
               (concession_id, effective_date, consumer_class, subgroup,
                tariff_energy, tariff_tusd, tariff_demand,
                tariff_peak, tariff_offpeak,
                bandeira_verde, bandeira_amarela, bandeira_vermelha1, bandeira_vermelha2)
               VALUES (
                   (SELECT id FROM centelha.distribution_concessions
                    WHERE name ILIKE $1 OR trading_name ILIKE $1 LIMIT 1),
                   $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13
               )
               ON CONFLICT (concession_id, effective_date, consumer_class, subgroup)
               DO UPDATE SET
                   tariff_energy = EXCLUDED.tariff_energy,
                   tariff_tusd = EXCLUDED.tariff_tusd,
                   tariff_demand = EXCLUDED.tariff_demand,
                   tariff_peak = EXCLUDED.tariff_peak,
                   tariff_offpeak = EXCLUDED.tariff_offpeak,
                   bandeira_verde = EXCLUDED.bandeira_verde,
                   bandeira_amarela = EXCLUDED.bandeira_amarela,
                   bandeira_vermelha1 = EXCLUDED.bandeira_vermelha1,
                   bandeira_vermelha2 = EXCLUDED.bandeira_vermelha2,
                   ingested_at = NOW()"#,
        )
        .bind(format!("%{}%", distribuidora))
        .bind(effective_date)
        .bind(&classe)
        .bind(&subgrupo)
        .bind(tariff_energy)
        .bind(tariff_tusd)
        .bind(tariff_demand)
        .bind(tariff_peak)
        .bind(tariff_offpeak)
        .bind(bandeira_verde)
        .bind(bandeira_amarela)
        .bind(bandeira_vermelha1)
        .bind(bandeira_vermelha2)
        .execute(pool)
        .await;

        match result {
            Ok(_) => count += 1,
            Err(e) => warn!(distribuidora, error = %e, "Failed to upsert tariff"),
        }
    }

    info!(count, "ANEEL tariff ingestion complete");
    Ok(count)
}

fn json_str(record: &serde_json::Value, key: &str) -> Option<String> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        _ => None,
    })
}

fn json_num(record: &serde_json::Value, key: &str) -> Option<f64> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => {
            let normalized = normalize_brazilian_decimal(s.trim());
            normalized.parse().ok()
        }
        _ => None,
    })
}

fn parse_date(s: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
        .or_else(|_| chrono::NaiveDate::parse_from_str(s.trim(), "%d/%m/%Y"))
        .ok()
}

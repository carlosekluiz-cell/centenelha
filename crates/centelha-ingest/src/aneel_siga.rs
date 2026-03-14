use anyhow::Result;
use shared_ingest::ckan::CkanClient;
use sqlx::PgPool;
use tracing::{info, warn};

const SIGA_DATASET: &str = "siga-sistema-de-informacoes-de-geracao-da-aneel";
const PAGE_SIZE: u32 = 32_000;

pub async fn ingest(pool: &PgPool, ckan: &CkanClient) -> Result<usize> {
    info!("Starting ANEEL SIGA power plants ingestion");

    let package = ckan.package_show(SIGA_DATASET).await?;

    let resource = package
        .resources
        .first()
        .ok_or_else(|| anyhow::anyhow!("No resources found in SIGA dataset"))?;

    let resource_id = &resource.id;
    info!(resource_id, "Fetching SIGA data via datastore_search");

    let records = ckan.datastore_search_all(resource_id, None, PAGE_SIZE).await?;
    info!(total = records.len(), "Fetched all SIGA records");

    let mut count = 0usize;

    for record in &records {
        let aneel_code = json_str(record, "CodEmpreendimento")
            .or_else(|| json_str(record, "CodCEG"))
            .unwrap_or_default();

        if aneel_code.is_empty() {
            continue;
        }

        let name = json_str(record, "NomEmpreendimento")
            .or_else(|| json_str(record, "NomeEmpreendimento"));
        let owner = json_str(record, "NomProprietario")
            .or_else(|| json_str(record, "Proprietario"));
        let owner_cnpj = json_str(record, "NumCNPJProprietario")
            .or_else(|| json_str(record, "CNPJ"));
        let fuel_type = json_str(record, "DscFonteGeracao")
            .or_else(|| json_str(record, "Combustivel"))
            .or_else(|| json_str(record, "Fonte"));
        let capacity_kw = json_num(record, "MdaPotenciaFiscalizadaKW")
            .or_else(|| json_num(record, "PotenciaFiscalizada"));
        let capacity_granted = json_num(record, "MdaPotenciaOutorgadaKW")
            .or_else(|| json_num(record, "PotenciaOutorgada"));
        let status = json_str(record, "DscFaseEmpreendimento")
            .or_else(|| json_str(record, "Fase"));
        let connection = json_str(record, "DscTipoConexao");
        let municipio = json_str(record, "NomMunicipio")
            .or_else(|| json_str(record, "Municipio"));
        let date_str = json_str(record, "DthInicioOperacao")
            .or_else(|| json_str(record, "DataOperacao"));
        let latitude = json_num(record, "NumLatitude")
            .or_else(|| json_num(record, "Latitude"));
        let longitude = json_num(record, "NumLongitude")
            .or_else(|| json_num(record, "Longitude"));

        let commissioning_date = date_str.as_deref().and_then(parse_date_flexible);

        let result = sqlx::query(
            r#"INSERT INTO centelha.power_plants
               (aneel_code, name, owner, owner_cnpj, fuel_type, capacity_kw,
                capacity_granted_kw, status, connection_type, municipality_id,
                location, commissioning_date)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9,
                       (SELECT id FROM shared.municipalities WHERE name ILIKE $10 LIMIT 1),
                       CASE WHEN $11::double precision IS NOT NULL AND $12::double precision IS NOT NULL
                            THEN ST_SetSRID(ST_MakePoint($12::double precision, $11::double precision), 4326)
                            ELSE NULL END,
                       $13)
               ON CONFLICT (aneel_code) DO UPDATE SET
                   name = EXCLUDED.name,
                   owner = EXCLUDED.owner,
                   fuel_type = EXCLUDED.fuel_type,
                   capacity_kw = EXCLUDED.capacity_kw,
                   capacity_granted_kw = EXCLUDED.capacity_granted_kw,
                   status = EXCLUDED.status,
                   updated_at = NOW()"#,
        )
        .bind(&aneel_code)
        .bind(&name)
        .bind(&owner)
        .bind(&owner_cnpj)
        .bind(&fuel_type)
        .bind(capacity_kw)
        .bind(capacity_granted)
        .bind(&status)
        .bind(&connection)
        .bind(&municipio)
        .bind(latitude)
        .bind(longitude)
        .bind(commissioning_date)
        .execute(pool)
        .await;

        match result {
            Ok(_) => count += 1,
            Err(e) => warn!(aneel_code, error = %e, "Failed to upsert power plant"),
        }
    }

    info!(count, "ANEEL SIGA ingestion complete");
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
            let normalized = shared_ingest::csv_loader::normalize_brazilian_decimal(s.trim());
            normalized.parse().ok()
        }
        _ => None,
    })
}

fn parse_date_flexible(s: &str) -> Option<chrono::NaiveDate> {
    // Try yyyy-mm-dd
    if let Ok(d) = chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d") {
        return Some(d);
    }
    // Try dd/mm/yyyy
    if let Ok(d) = chrono::NaiveDate::parse_from_str(s.trim(), "%d/%m/%Y") {
        return Some(d);
    }
    // Try ISO datetime
    if let Some(date_part) = s.split('T').next() {
        if let Ok(d) = chrono::NaiveDate::parse_from_str(date_part.trim(), "%Y-%m-%d") {
            return Some(d);
        }
    }
    None
}

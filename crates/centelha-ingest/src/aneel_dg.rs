use anyhow::Result;
use shared_ingest::ckan::CkanClient;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

const DG_DATASET: &str = "relacao-de-empreendimentos-de-geracao-distribuida";
const BATCH_SIZE: usize = 10_000;

pub async fn ingest(pool: &PgPool, ckan: &CkanClient) -> Result<usize> {
    info!("Starting ANEEL DG registry ingestion");

    // Get the dataset to find the CSV resource
    let package = ckan.package_show(DG_DATASET).await?;

    let csv_resource = package
        .resources
        .iter()
        .find(|r| {
            r.format
                .as_deref()
                .map(|f| f.to_uppercase() == "CSV")
                .unwrap_or(false)
        })
        .ok_or_else(|| anyhow::anyhow!("No CSV resource found in DG dataset"))?;

    let csv_url = csv_resource
        .url
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("CSV resource has no URL"))?;

    info!(url = csv_url, "Downloading DG bulk CSV");
    let csv_bytes = ckan.download_csv(csv_url).await?;
    info!(size_mb = csv_bytes.len() / 1_048_576, "CSV downloaded");

    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(true)
        .from_reader(csv_bytes.as_slice());

    let headers = reader.headers()?.clone();
    info!(columns = headers.len(), "CSV headers parsed");

    // Map expected columns (ANEEL DG registry column names)
    let col_idx = |name: &str| -> Option<usize> {
        headers.iter().position(|h| h.trim().eq_ignore_ascii_case(name))
    };

    let idx_code = col_idx("CodEmpreendimento").or_else(|| col_idx("CodGeracaoDistribuida"));
    let idx_uf = col_idx("SigUF").or_else(|| col_idx("UF"));
    let idx_municipio = col_idx("NomMunicipio").or_else(|| col_idx("Municipio"));
    let idx_tecnologia = col_idx("DscFonteGeracao").or_else(|| col_idx("Fonte")).or_else(|| col_idx("TipoGeracao"));
    let idx_potencia = col_idx("MdaPotenciaInstaladaKW").or_else(|| col_idx("PotenciaInstalada")).or_else(|| col_idx("Potencia"));
    let idx_classe = col_idx("DscClasseConsumo").or_else(|| col_idx("ClasseConsumo"));
    let idx_data = col_idx("DthConexao").or_else(|| col_idx("DataConexao"));
    let idx_modalidade = col_idx("DscModalidadeHabilitado").or_else(|| col_idx("Modalidade"));
    let idx_qtd_uc = col_idx("QtdUCRecebeCredito").or_else(|| col_idx("QtdUC"));
    let idx_distribuidora = col_idx("NomDistribuidora").or_else(|| col_idx("Distribuidora"));

    let mut total_rows = 0usize;
    let mut batch = Vec::with_capacity(BATCH_SIZE);
    let mut skipped = 0usize;

    for result in reader.records() {
        let record = match result {
            Ok(r) => r,
            Err(e) => {
                warn!("Skipping malformed CSV row: {}", e);
                skipped += 1;
                continue;
            }
        };

        let get = |idx: Option<usize>| -> String {
            idx.and_then(|i| record.get(i))
                .unwrap_or("")
                .trim()
                .to_string()
        };

        let code = get(idx_code);
        let _uf = get(idx_uf);
        let municipio = get(idx_municipio);
        let tecnologia = get(idx_tecnologia);
        let potencia_raw = get(idx_potencia);
        let classe = get(idx_classe);
        let data_conexao = get(idx_data);
        let modalidade = get(idx_modalidade);
        let qtd_uc_raw = get(idx_qtd_uc);
        let distribuidora = get(idx_distribuidora);

        // Normalize capacity (Brazilian decimal)
        let potencia = normalize_brazilian_decimal(&potencia_raw);

        // Parse connection date (multiple formats: dd/mm/yyyy, yyyy-mm-dd)
        let date_sql = if data_conexao.contains('/') {
            let parts: Vec<&str> = data_conexao.split('/').collect();
            if parts.len() == 3 {
                format!("{}-{}-{}", parts[2], parts[1], parts[0])
            } else {
                String::new()
            }
        } else {
            data_conexao.clone()
        };

        let qtd_uc = qtd_uc_raw.parse::<i32>().unwrap_or(0);

        // Escape single quotes for SQL
        let esc = |s: &str| s.replace('\'', "''");

        let values = format!(
            "({},{},{},{},{},{},{},{},{})",
            sql_str_or_null(&esc(&code)),
            sql_municipality_lookup(&esc(&municipio)),
            sql_concession_lookup(&esc(&distribuidora)),
            sql_str_or_null(&esc(&tecnologia)),
            sql_num_or_null(&potencia),
            sql_str_or_null(&esc(&classe)),
            sql_date_or_null(&date_sql),
            sql_str_or_null(&esc(&modalidade)),
            if qtd_uc > 0 { qtd_uc.to_string() } else { "NULL".to_string() },
        );

        batch.push(values);

        if batch.len() >= BATCH_SIZE {
            let inserted = flush_dg_batch(pool, &batch).await?;
            total_rows += inserted;
            batch.clear();

            if total_rows % 100_000 == 0 {
                info!(total_rows, "DG ingestion progress");
            }
        }
    }

    // Flush remaining
    if !batch.is_empty() {
        let inserted = flush_dg_batch(pool, &batch).await?;
        total_rows += inserted;
    }

    info!(total_rows, skipped, "ANEEL DG ingestion complete");
    Ok(total_rows)
}

async fn flush_dg_batch(pool: &PgPool, values: &[String]) -> Result<usize> {
    if values.is_empty() {
        return Ok(0);
    }

    let sql = format!(
        r#"INSERT INTO centelha.distributed_generation
           (aneel_code, municipality_id, concession_id, technology, capacity_kw,
            consumer_class, connection_date, compensation_type, num_consumer_units)
           VALUES {}
           ON CONFLICT DO NOTHING"#,
        values.join(",")
    );

    let result = sqlx::query(&sql).execute(pool).await?;
    Ok(result.rows_affected() as usize)
}

fn sql_str_or_null(s: &str) -> String {
    if s.is_empty() {
        "NULL".to_string()
    } else {
        format!("'{}'", s)
    }
}

fn sql_num_or_null(s: &str) -> String {
    if s.is_empty() {
        "NULL".to_string()
    } else {
        s.to_string()
    }
}

fn sql_date_or_null(s: &str) -> String {
    if s.is_empty() || s.len() < 8 {
        "NULL".to_string()
    } else {
        format!("'{}'::date", s)
    }
}

fn sql_municipality_lookup(name: &str) -> String {
    if name.is_empty() {
        "NULL".to_string()
    } else {
        format!(
            "(SELECT id FROM shared.municipalities WHERE name ILIKE '{}' LIMIT 1)",
            name
        )
    }
}

fn sql_concession_lookup(name: &str) -> String {
    if name.is_empty() {
        "NULL".to_string()
    } else {
        format!(
            "(SELECT id FROM centelha.distribution_concessions WHERE name ILIKE '{}' OR trading_name ILIKE '{}' LIMIT 1)",
            name, name
        )
    }
}

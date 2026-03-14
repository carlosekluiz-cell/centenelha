use anyhow::Result;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};

pub async fn ingest(pool: &PgPool, ccee_api_base: &str) -> Result<usize> {
    info!("Starting CCEE auction results ingestion");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;

    // Fetch auction results from CCEE CKAN-style API
    let mut all_records = Vec::new();
    let mut offset: u32 = 0;
    let page_size: u32 = 32_000;

    loop {
        let url = format!(
            "{}/api/3/action/datastore_search?resource_id=leiloes&limit={}&offset={}",
            ccee_api_base.trim_end_matches('/'),
            page_size,
            offset
        );

        let resp = match client.get(&url).send().await {
            Ok(r) => r,
            Err(e) => {
                warn!(error = %e, "CCEE auction API request failed");
                break;
            }
        };

        let body: serde_json::Value = match resp.json().await {
            Ok(b) => b,
            Err(e) => {
                warn!(error = %e, "Failed to parse CCEE auction response");
                break;
            }
        };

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

    info!(total = all_records.len(), "Fetched CCEE auction records");

    // Store auction results as JSONB in a general-purpose table
    // First ensure the table exists (it may not be in migrations if this is a flexible store)
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS centelha.auction_results (
            id SERIAL PRIMARY KEY,
            auction_type VARCHAR(50),
            auction_year INTEGER,
            auction_number INTEGER,
            product VARCHAR(100),
            seller VARCHAR(500),
            buyer VARCHAR(500),
            price_brl_mwh NUMERIC(10,2),
            quantity_mw NUMERIC(10,2),
            contract_start DATE,
            contract_end DATE,
            raw_data JSONB,
            ingested_at TIMESTAMPTZ DEFAULT NOW(),
            UNIQUE(auction_type, auction_year, auction_number, seller, product)
        )"#,
    )
    .execute(pool)
    .await?;

    let mut count = 0usize;

    for record in &all_records {
        let auction_type = get_str(record, "tipo_leilao")
            .or_else(|| get_str(record, "TipoLeilao"));
        let auction_year = get_int(record, "ano_leilao")
            .or_else(|| get_int(record, "AnoLeilao"));
        let auction_number = get_int(record, "numero_leilao")
            .or_else(|| get_int(record, "NumeroLeilao"));
        let product = get_str(record, "produto")
            .or_else(|| get_str(record, "Produto"));
        let seller = get_str(record, "vendedor")
            .or_else(|| get_str(record, "Vendedor"));
        let buyer = get_str(record, "comprador")
            .or_else(|| get_str(record, "Comprador"));
        let price = get_num(record, "preco_brl_mwh")
            .or_else(|| get_num(record, "Preco"))
            .or_else(|| get_num(record, "val_preco"));
        let quantity = get_num(record, "quantidade_mw")
            .or_else(|| get_num(record, "Quantidade"));

        let result = sqlx::query(
            r#"INSERT INTO centelha.auction_results
               (auction_type, auction_year, auction_number, product, seller, buyer,
                price_brl_mwh, quantity_mw, raw_data)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
               ON CONFLICT DO NOTHING"#,
        )
        .bind(&auction_type)
        .bind(auction_year)
        .bind(auction_number)
        .bind(&product)
        .bind(&seller)
        .bind(&buyer)
        .bind(price)
        .bind(quantity)
        .bind(record)
        .execute(pool)
        .await;

        match result {
            Ok(_) => count += 1,
            Err(e) => warn!(error = %e, "Failed to insert auction record"),
        }
    }

    info!(count, "CCEE auction ingestion complete");
    Ok(count)
}

fn get_str(record: &serde_json::Value, key: &str) -> Option<String> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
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

fn get_int(record: &serde_json::Value, key: &str) -> Option<i32> {
    record.get(key).and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_i64().map(|i| i as i32),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    })
}

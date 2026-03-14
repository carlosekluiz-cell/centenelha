pub mod aneel_dg;
pub mod aneel_siga;
pub mod aneel_tariff;
pub mod aneel_dec_fec;
pub mod ons_generation;
pub mod ons_load;
pub mod ons_reservoir;
pub mod ccee_pld;
pub mod ccee_auction;
pub mod inmet_solar;

use anyhow::Result;
use sqlx::PgPool;
use tracing::info;

pub async fn run_all_ingestion(
    pool: &PgPool,
    aneel_ckan_base: &str,
    ons_ckan_base: &str,
    ccee_api_base: &str,
) -> Result<()> {
    info!("Starting full ingestion pipeline");

    let aneel = shared_ingest::ckan::CkanClient::new(aneel_ckan_base);
    let ons = shared_ingest::ckan::CkanClient::new(ons_ckan_base);

    // ANEEL ingestors
    let count = aneel_siga::ingest(pool, &aneel).await?;
    info!(count, "ANEEL SIGA ingestion complete");

    let count = aneel_dg::ingest(pool, &aneel).await?;
    info!(count, "ANEEL DG ingestion complete");

    let count = aneel_tariff::ingest(pool, &aneel).await?;
    info!(count, "ANEEL Tariff ingestion complete");

    let count = aneel_dec_fec::ingest(pool, &aneel).await?;
    info!(count, "ANEEL DEC/FEC ingestion complete");

    // ONS ingestors
    let count = ons_generation::ingest(pool, &ons).await?;
    info!(count, "ONS Generation ingestion complete");

    let count = ons_load::ingest(pool, &ons).await?;
    info!(count, "ONS Load ingestion complete");

    let count = ons_reservoir::ingest(pool, &ons).await?;
    info!(count, "ONS Reservoir ingestion complete");

    // CCEE
    let count = ccee_pld::ingest(pool, ccee_api_base).await?;
    info!(count, "CCEE PLD ingestion complete");

    let count = ccee_auction::ingest(pool, ccee_api_base).await?;
    info!(count, "CCEE Auction ingestion complete");

    // INMET (uses direct file download, no CKAN)
    let count = inmet_solar::ingest(pool).await?;
    info!(count, "INMET Solar ingestion complete");

    info!("Full ingestion pipeline complete");
    Ok(())
}

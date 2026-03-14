use anyhow::Result;
use tonic::transport::Server;
use tracing::info;

pub mod proto {
    tonic::include_proto!("centelha");
}

use proto::centelha_service_server::{CentelhaService, CentelhaServiceServer};

pub struct CentelhaServiceImpl {
    pool: sqlx::PgPool,
}

#[tonic::async_trait]
impl CentelhaService for CentelhaServiceImpl {
    async fn compute_dg_intelligence(
        &self,
        _request: tonic::Request<proto::ComputeRequest>,
    ) -> Result<tonic::Response<proto::ComputeResponse>, tonic::Status> {
        match centelha_core::dg_intelligence::compute_dg_intelligence(&self.pool).await {
            Ok(count) => Ok(tonic::Response::new(proto::ComputeResponse {
                rows_affected: count as i64,
                message: format!("Computed DG intelligence for {} municipalities", count),
            })),
            Err(e) => Err(tonic::Status::internal(e.to_string())),
        }
    }

    async fn compute_concession_health(
        &self,
        _request: tonic::Request<proto::ComputeRequest>,
    ) -> Result<tonic::Response<proto::ComputeResponse>, tonic::Status> {
        match centelha_core::concession_health::compute_concession_health(&self.pool).await {
            Ok(count) => Ok(tonic::Response::new(proto::ComputeResponse {
                rows_affected: count as i64,
                message: format!("Computed concession health for {} concessions", count),
            })),
            Err(e) => Err(tonic::Status::internal(e.to_string())),
        }
    }

    async fn calculate_payback(
        &self,
        request: tonic::Request<proto::PaybackRequest>,
    ) -> Result<tonic::Response<proto::PaybackResponse>, tonic::Status> {
        let req = request.into_inner();
        match centelha_core::payback_calculator::calculate_payback(
            &self.pool,
            req.municipality_id,
            req.system_size_kwp,
            &req.consumer_class,
        )
        .await
        {
            Ok(result) => Ok(tonic::Response::new(proto::PaybackResponse {
                simple_payback_years: result.simple_payback_years,
                irr: result.irr,
                monthly_savings_brl: result.monthly_savings_brl,
                lcoe: result.lcoe,
                total_25yr_savings: result.total_25yr_savings,
            })),
            Err(e) => Err(tonic::Status::internal(e.to_string())),
        }
    }

    async fn calculate_migration_savings(
        &self,
        request: tonic::Request<proto::MigrationRequest>,
    ) -> Result<tonic::Response<proto::MigrationResponse>, tonic::Status> {
        let req = request.into_inner();
        match centelha_core::migration_calc::calculate_migration_savings(
            &self.pool,
            req.demand_kw,
            req.consumption_kwh,
            req.concession_id,
            &req.voltage_level,
        )
        .await
        {
            Ok(result) => Ok(tonic::Response::new(proto::MigrationResponse {
                current_cost_brl: result.current_annual_cost_brl,
                free_market_cost_brl: result.free_market_annual_cost_brl,
                annual_savings_brl: result.annual_savings_brl,
                savings_pct: result.savings_pct,
                migration_payback_months: result.migration_payback_months,
            })),
            Err(e) => Err(tonic::Status::internal(e.to_string())),
        }
    }

    async fn run_ingestion(
        &self,
        _request: tonic::Request<proto::IngestionRequest>,
    ) -> Result<tonic::Response<proto::ComputeResponse>, tonic::Status> {
        let aneel_base =
            std::env::var("ANEEL_CKAN_BASE").unwrap_or_else(|_| "https://dadosabertos.aneel.gov.br".to_string());
        let ons_base =
            std::env::var("ONS_CKAN_BASE").unwrap_or_else(|_| "https://dados.ons.org.br".to_string());
        let ccee_base =
            std::env::var("CCEE_API_BASE").unwrap_or_else(|_| "https://dadosabertos.ccee.org.br".to_string());

        match centelha_ingest::run_all_ingestion(&self.pool, &aneel_base, &ons_base, &ccee_base)
            .await
        {
            Ok(()) => Ok(tonic::Response::new(proto::ComputeResponse {
                rows_affected: 0,
                message: "Ingestion pipeline completed".to_string(),
            })),
            Err(e) => Err(tonic::Status::internal(e.to_string())),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "centelha_service=info,shared_db=info".into()),
        )
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://centelha:centelha@localhost:5434/centelha".to_string());

    let port: u16 = std::env::var("GRPC_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(50053);

    let pool = shared_db::pool::create_pool(&database_url).await?;
    info!("Connected to database");

    let service = CentelhaServiceImpl { pool };

    let addr = format!("0.0.0.0:{}", port).parse()?;
    info!("Starting gRPC server on {}", addr);

    Server::builder()
        .add_service(CentelhaServiceServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}

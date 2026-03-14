use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tracing::info;

use crate::tariff_engine::TariffEngine;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationResult {
    pub current_annual_cost_brl: f64,
    pub free_market_annual_cost_brl: f64,
    pub annual_savings_brl: f64,
    pub savings_pct: f64,
    pub migration_payback_months: i32,
    pub recommended: bool,
    pub demand_kw: f64,
    pub consumption_kwh: f64,
}

pub async fn calculate_migration_savings(
    pool: &PgPool,
    demand_kw: f64,
    consumption_kwh: f64,
    concession_id: i32,
    voltage_level: &str,
) -> Result<MigrationResult> {
    info!(demand_kw, consumption_kwh, concession_id, voltage_level, "Calculating migration savings");

    // Determine subgroup from voltage level
    let subgroup = match voltage_level.to_uppercase().as_str() {
        "A1" | "A2" | "A3" | "A3A" | "A4" | "AS" => voltage_level.to_uppercase(),
        _ => "A4".to_string(), // Default to A4 (2.3-25kV)
    };

    // Get current captive tariff
    let tariff = TariffEngine::lookup(pool, concession_id, "industrial", Some(&subgroup)).await?;

    let tariff_energy = tariff
        .as_ref()
        .and_then(|t| t.tariff_energy)
        .map(|d| d.to_string().parse::<f64>().unwrap_or(0.0))
        .unwrap_or(0.45);
    let tariff_tusd = tariff
        .as_ref()
        .and_then(|t| t.tariff_tusd)
        .map(|d| d.to_string().parse::<f64>().unwrap_or(0.0))
        .unwrap_or(0.25);
    let tariff_demand = tariff
        .as_ref()
        .and_then(|t| t.tariff_demand)
        .map(|d| d.to_string().parse::<f64>().unwrap_or(0.0))
        .unwrap_or(30.0);

    // Current captive cost (monthly × 12)
    let monthly_energy_cost = consumption_kwh * (tariff_energy + tariff_tusd);
    let monthly_demand_cost = demand_kw * tariff_demand;
    let current_annual_cost = (monthly_energy_cost + monthly_demand_cost) * 12.0;

    // Estimated free market cost
    // Get recent average PLD
    let pld: Option<(Option<rust_decimal::Decimal>,)> = sqlx::query_as(
        r#"SELECT AVG(pld_brl_mwh) FROM centelha.energy_prices
           WHERE ts >= NOW() - INTERVAL '3 months'"#,
    )
    .fetch_optional(pool)
    .await?;

    let avg_pld = pld
        .and_then(|p| p.0)
        .map(|d| d.to_string().parse::<f64>().unwrap_or(150.0))
        .unwrap_or(150.0); // R$/MWh

    // Free market: energy at PLD + typical discount (15-25%)
    let discount = 0.20; // 20% average discount
    let free_market_energy_price = avg_pld / 1000.0 * (1.0 - discount); // Convert MWh to kWh
    let tusd_cost = tariff_tusd; // TUSD still applies in free market

    // Migration costs (one-time)
    let migration_fee = 5000.0; // Typical migration fee
    let energy_management_monthly = 500.0; // Monthly management fee

    let free_market_monthly_cost = consumption_kwh * (free_market_energy_price + tusd_cost)
        + demand_kw * tariff_demand
        + energy_management_monthly;
    let free_market_annual_cost = free_market_monthly_cost * 12.0;

    let annual_savings = current_annual_cost - free_market_annual_cost;
    let savings_pct = if current_annual_cost > 0.0 {
        (annual_savings / current_annual_cost) * 100.0
    } else {
        0.0
    };

    let migration_payback_months = if annual_savings > 0.0 {
        ((migration_fee / (annual_savings / 12.0)).ceil() as i32).max(1)
    } else {
        999
    };

    let recommended = savings_pct >= 10.0 && demand_kw >= 500.0;

    Ok(MigrationResult {
        current_annual_cost_brl: current_annual_cost,
        free_market_annual_cost_brl: free_market_annual_cost,
        annual_savings_brl: annual_savings,
        savings_pct,
        migration_payback_months,
        recommended,
        demand_kw,
        consumption_kwh,
    })
}

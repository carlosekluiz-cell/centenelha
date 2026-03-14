use anyhow::Result;
use chrono::Datelike;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tracing::info;

use crate::tariff_engine::TariffEngine;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaybackResult {
    pub simple_payback_years: f64,
    pub irr: f64,
    pub monthly_savings_brl: f64,
    pub lcoe: f64,
    pub total_25yr_savings: f64,
    pub system_cost_brl: f64,
    pub annual_generation_kwh: f64,
    pub tusd_fio_b_annual_cost: f64,
}

/// Lei 14.300 TUSD Fio B progressive schedule
fn tusd_fio_b_pct(year: i32) -> f64 {
    match year {
        2025 => 0.15,
        2026 => 0.30,
        2027 => 0.45,
        2028 => 0.60,
        2029 => 0.75,
        y if y >= 2030 => 0.90,
        _ => 0.0,
    }
}

pub async fn calculate_payback(
    pool: &PgPool,
    municipality_id: i32,
    system_size_kwp: f64,
    consumer_class: &str,
) -> Result<PaybackResult> {
    info!(municipality_id, system_size_kwp, consumer_class, "Calculating payback");

    // Get solar potential for this municipality
    let solar: Option<(Option<rust_decimal::Decimal>, Option<rust_decimal::Decimal>)> =
        sqlx::query_as(
            r#"SELECT annual_yield_kwh_kwp, avg_ghi_kwh_m2_day
               FROM centelha.solar_potential
               WHERE municipality_id = $1"#,
        )
        .bind(municipality_id)
        .fetch_optional(pool)
        .await?;

    let annual_yield = solar
        .as_ref()
        .and_then(|s| s.0)
        .map(|d| d.to_string().parse::<f64>().unwrap_or(1400.0))
        .unwrap_or(1400.0); // Default Brazilian average

    let annual_generation_kwh = system_size_kwp * annual_yield;

    // Get concession for this municipality
    let concession: Option<(Option<i32>,)> = sqlx::query_as(
        r#"SELECT concession_id FROM centelha.distributed_generation
           WHERE municipality_id = $1 AND concession_id IS NOT NULL
           LIMIT 1"#,
    )
    .bind(municipality_id)
    .fetch_optional(pool)
    .await?;

    let concession_id = concession.and_then(|c| c.0).unwrap_or(1);

    // Get tariff
    let tariff = TariffEngine::lookup(pool, concession_id, consumer_class, None).await?;
    let tariff_total = tariff
        .as_ref()
        .map(|t| {
            let e = t
                .tariff_energy
                .map(|d| d.to_string().parse::<f64>().unwrap_or(0.0))
                .unwrap_or(0.0);
            let u = t
                .tariff_tusd
                .map(|d| d.to_string().parse::<f64>().unwrap_or(0.0))
                .unwrap_or(0.0);
            e + u
        })
        .unwrap_or(0.80); // Default R$/kWh

    let tusd_fio_b = tariff
        .as_ref()
        .and_then(|t| t.tusd_fio_b)
        .map(|d| d.to_string().parse::<f64>().unwrap_or(0.0))
        .unwrap_or(0.0);

    // System cost estimate (R$/Wp) — average Brazilian market
    let cost_per_wp = 4.50; // R$/Wp average for residential in 2026
    let system_cost_brl = system_size_kwp * 1000.0 * cost_per_wp;

    // Monthly savings (without TUSD Fio B deduction)
    let monthly_generation = annual_generation_kwh / 12.0;
    let gross_monthly_savings = monthly_generation * tariff_total;

    // TUSD Fio B impact (current year)
    let current_year = chrono::Utc::now().date_naive().year();
    let fio_b_fraction = tusd_fio_b_pct(current_year);
    let tusd_fio_b_monthly = monthly_generation * tusd_fio_b * fio_b_fraction;
    let net_monthly_savings = gross_monthly_savings - tusd_fio_b_monthly;

    // Simple payback
    let simple_payback_years = if net_monthly_savings > 0.0 {
        system_cost_brl / (net_monthly_savings * 12.0)
    } else {
        99.0
    };

    // 25-year total savings with progressive TUSD Fio B
    let mut total_25yr_savings = 0.0f64;
    let mut cash_flows = vec![-system_cost_brl];
    for year_offset in 1..=25 {
        let year = current_year + year_offset;
        let fio_b_frac = tusd_fio_b_pct(year);
        let annual_savings =
            annual_generation_kwh * tariff_total - annual_generation_kwh * tusd_fio_b * fio_b_frac;
        total_25yr_savings += annual_savings;
        cash_flows.push(annual_savings);
    }

    // IRR approximation (Newton's method)
    let irr = compute_irr(&cash_flows);

    // LCOE (Levelized Cost of Energy)
    let discount_rate: f64 = 0.08; // 8% real discount rate
    let total_gen_discounted: f64 = (1..=25i32)
        .map(|y| annual_generation_kwh / (1.0_f64 + discount_rate).powi(y))
        .sum();
    let lcoe = system_cost_brl / total_gen_discounted;

    let tusd_fio_b_annual_cost = annual_generation_kwh * tusd_fio_b * fio_b_fraction;

    Ok(PaybackResult {
        simple_payback_years,
        irr,
        monthly_savings_brl: net_monthly_savings,
        lcoe,
        total_25yr_savings,
        system_cost_brl,
        annual_generation_kwh,
        tusd_fio_b_annual_cost,
    })
}

/// Compute IRR using Newton-Raphson method
fn compute_irr(cash_flows: &[f64]) -> f64 {
    let mut rate: f64 = 0.10; // Initial guess 10%

    for _ in 0..100 {
        let mut npv = 0.0_f64;
        let mut dnpv = 0.0_f64;

        for (t, &cf) in cash_flows.iter().enumerate() {
            let t = t as f64;
            npv += cf / (1.0_f64 + rate).powf(t);
            if t > 0.0 {
                dnpv -= t * cf / (1.0_f64 + rate).powf(t + 1.0);
            }
        }

        if dnpv.abs() < 1e-12 {
            break;
        }

        let new_rate = rate - npv / dnpv;
        if (new_rate - rate).abs() < 1e-8 {
            return new_rate;
        }
        rate = new_rate;

        // Safeguard
        if rate < -0.99 || rate > 10.0 {
            return 0.0;
        }
    }

    rate
}

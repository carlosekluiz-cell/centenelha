use anyhow::Result;
use chrono::Utc;
use sqlx::PgPool;
use tracing::info;

pub async fn compute_dg_intelligence(pool: &PgPool) -> Result<usize> {
    let today = Utc::now().date_naive();
    info!(%today, "Computing DG market intelligence");

    // Step 1: Get all municipalities that have DG installations
    let municipalities: Vec<(i32,)> = sqlx::query_as(
        "SELECT DISTINCT municipality_id FROM centelha.distributed_generation WHERE municipality_id IS NOT NULL"
    )
    .fetch_all(pool)
    .await?;

    let mut count = 0usize;

    for (municipality_id,) in &municipalities {
        // Total installations and capacity
        let stats: (Option<i64>, Option<rust_decimal::Decimal>) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint, SUM(capacity_kw)
               FROM centelha.distributed_generation
               WHERE municipality_id = $1"#,
        )
        .bind(municipality_id)
        .fetch_one(pool)
        .await?;

        let installations_total = stats.0.unwrap_or(0) as i32;
        let capacity_total_kw = stats.1.unwrap_or_default();

        // Get municipality households for penetration calculation
        let households: Option<(Option<i32>,)> = sqlx::query_as(
            "SELECT households FROM shared.municipalities WHERE id = $1"
        )
        .bind(municipality_id)
        .fetch_optional(pool)
        .await?;

        let hh = households.and_then(|h| h.0).unwrap_or(1);
        let penetration_pct = if hh > 0 {
            (installations_total as f64 / hh as f64) * 100.0
        } else {
            0.0
        };
        let installations_per_1000_hh = if hh > 0 {
            (installations_total as f64 / hh as f64) * 1000.0
        } else {
            0.0
        };

        // Growth: installations in last 30 days
        let recent_30d: (Option<i64>,) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint FROM centelha.distributed_generation
               WHERE municipality_id = $1
               AND connection_date >= CURRENT_DATE - INTERVAL '30 days'"#,
        )
        .bind(municipality_id)
        .fetch_one(pool)
        .await?;
        let installations_last_30d = recent_30d.0.unwrap_or(0) as i32;

        // Growth: installations in last 90 days
        let recent_90d: (Option<i64>,) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint FROM centelha.distributed_generation
               WHERE municipality_id = $1
               AND connection_date >= CURRENT_DATE - INTERVAL '90 days'"#,
        )
        .bind(municipality_id)
        .fetch_one(pool)
        .await?;
        let installations_last_90d = recent_90d.0.unwrap_or(0) as i32;

        // YoY growth rate
        let last_year: (Option<i64>,) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint FROM centelha.distributed_generation
               WHERE municipality_id = $1
               AND connection_date >= CURRENT_DATE - INTERVAL '2 years'
               AND connection_date < CURRENT_DATE - INTERVAL '1 year'"#,
        )
        .bind(municipality_id)
        .fetch_one(pool)
        .await?;
        let this_year: (Option<i64>,) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint FROM centelha.distributed_generation
               WHERE municipality_id = $1
               AND connection_date >= CURRENT_DATE - INTERVAL '1 year'"#,
        )
        .bind(municipality_id)
        .fetch_one(pool)
        .await?;
        let growth_rate_yoy = if last_year.0.unwrap_or(0) > 0 {
            ((this_year.0.unwrap_or(0) as f64 - last_year.0.unwrap_or(0) as f64)
                / last_year.0.unwrap_or(1) as f64)
                * 100.0
        } else {
            0.0
        };

        // MoM growth rate
        let prev_month: (Option<i64>,) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint FROM centelha.distributed_generation
               WHERE municipality_id = $1
               AND connection_date >= CURRENT_DATE - INTERVAL '60 days'
               AND connection_date < CURRENT_DATE - INTERVAL '30 days'"#,
        )
        .bind(municipality_id)
        .fetch_one(pool)
        .await?;
        let growth_rate_mom = if prev_month.0.unwrap_or(0) > 0 {
            ((installations_last_30d as f64 - prev_month.0.unwrap_or(0) as f64)
                / prev_month.0.unwrap_or(1) as f64)
                * 100.0
        } else {
            0.0
        };

        // Technology mix / consumer class breakdown
        let class_breakdown: Vec<(Option<String>, Option<i64>)> = sqlx::query_as(
            r#"SELECT consumer_class, COUNT(*)::bigint
               FROM centelha.distributed_generation
               WHERE municipality_id = $1
               GROUP BY consumer_class"#,
        )
        .bind(municipality_id)
        .fetch_all(pool)
        .await?;

        let total_f = installations_total.max(1) as f64;
        let mut residential_pct = 0.0f64;
        let mut commercial_pct = 0.0f64;
        let mut industrial_pct = 0.0f64;
        let mut rural_pct = 0.0f64;

        for (class, cnt) in &class_breakdown {
            let pct = cnt.unwrap_or(0) as f64 / total_f * 100.0;
            match class.as_deref() {
                Some(c) if c.to_lowercase().contains("residencial") => residential_pct = pct,
                Some(c) if c.to_lowercase().contains("comercial") => commercial_pct = pct,
                Some(c) if c.to_lowercase().contains("industrial") => industrial_pct = pct,
                Some(c) if c.to_lowercase().contains("rural") => rural_pct = pct,
                _ => {}
            }
        }

        // Average system size
        let avg_size: (Option<rust_decimal::Decimal>,) = sqlx::query_as(
            r#"SELECT AVG(capacity_kw)
               FROM centelha.distributed_generation
               WHERE municipality_id = $1"#,
        )
        .bind(municipality_id)
        .fetch_one(pool)
        .await?;

        // Get concession_id for this municipality
        let concession: Option<(Option<i32>,)> = sqlx::query_as(
            r#"SELECT concession_id FROM centelha.distributed_generation
               WHERE municipality_id = $1 AND concession_id IS NOT NULL
               LIMIT 1"#,
        )
        .bind(municipality_id)
        .fetch_optional(pool)
        .await?;
        let concession_id = concession.and_then(|c| c.0);

        // Get solar potential for irradiation score
        let solar: Option<(Option<rust_decimal::Decimal>,)> = sqlx::query_as(
            "SELECT avg_ghi_kwh_m2_day FROM centelha.solar_potential WHERE municipality_id = $1",
        )
        .bind(municipality_id)
        .fetch_optional(pool)
        .await?;
        let ghi = solar
            .and_then(|s| s.0)
            .map(|d| d.to_string().parse::<f64>().unwrap_or(4.5))
            .unwrap_or(4.5);

        // Get local tariff average
        let tariff: Option<(Option<rust_decimal::Decimal>,)> = sqlx::query_as(
            r#"SELECT AVG(tariff_energy + tariff_tusd)
               FROM centelha.tariff_structure
               WHERE concession_id = $1
               AND consumer_class ILIKE '%residencial%'"#,
        )
        .bind(concession_id)
        .fetch_optional(pool)
        .await?;
        let local_tariff_avg = tariff.and_then(|t| t.0).unwrap_or_default();

        // Market saturation
        let market_potential_households = hh;
        let market_saturation_pct = penetration_pct;

        // Opportunity score (0-100 composite)
        // 30% irradiation + 25% tariff + 20% low saturation + 15% growth + 10% low competition
        let irr_score = ((ghi - 3.0) / (6.5 - 3.0) * 100.0).clamp(0.0, 100.0);
        let tariff_f = local_tariff_avg
            .to_string()
            .parse::<f64>()
            .unwrap_or(0.6);
        let tariff_score = ((tariff_f - 0.3) / (1.2 - 0.3) * 100.0).clamp(0.0, 100.0);
        let saturation_score = (100.0 - market_saturation_pct).clamp(0.0, 100.0);
        let growth_score = (growth_rate_yoy / 2.0).clamp(0.0, 100.0);
        let competition_density: i16 = (installations_total / 100).min(100) as i16;
        let competition_score = (100.0 - competition_density as f64).clamp(0.0, 100.0);

        let opportunity_score = (irr_score * 0.30
            + tariff_score * 0.25
            + saturation_score * 0.20
            + growth_score * 0.15
            + competition_score * 0.10) as i16;

        // Upsert into dg_market_intelligence
        sqlx::query(
            r#"INSERT INTO centelha.dg_market_intelligence (
                municipality_id, concession_id, computed_date,
                installations_total, capacity_total_kw, installations_per_1000_hh,
                penetration_pct, growth_rate_mom, growth_rate_yoy,
                installations_last_30d, installations_last_90d,
                avg_system_size_kw, residential_pct, commercial_pct,
                industrial_pct, rural_pct, local_tariff_avg,
                market_potential_households, market_saturation_pct,
                opportunity_score, competition_density
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21)
            ON CONFLICT (municipality_id, computed_date) DO UPDATE SET
                concession_id = EXCLUDED.concession_id,
                installations_total = EXCLUDED.installations_total,
                capacity_total_kw = EXCLUDED.capacity_total_kw,
                installations_per_1000_hh = EXCLUDED.installations_per_1000_hh,
                penetration_pct = EXCLUDED.penetration_pct,
                growth_rate_mom = EXCLUDED.growth_rate_mom,
                growth_rate_yoy = EXCLUDED.growth_rate_yoy,
                installations_last_30d = EXCLUDED.installations_last_30d,
                installations_last_90d = EXCLUDED.installations_last_90d,
                avg_system_size_kw = EXCLUDED.avg_system_size_kw,
                residential_pct = EXCLUDED.residential_pct,
                commercial_pct = EXCLUDED.commercial_pct,
                industrial_pct = EXCLUDED.industrial_pct,
                rural_pct = EXCLUDED.rural_pct,
                local_tariff_avg = EXCLUDED.local_tariff_avg,
                market_potential_households = EXCLUDED.market_potential_households,
                market_saturation_pct = EXCLUDED.market_saturation_pct,
                opportunity_score = EXCLUDED.opportunity_score,
                competition_density = EXCLUDED.competition_density"#,
        )
        .bind(municipality_id)
        .bind(concession_id)
        .bind(today)
        .bind(installations_total)
        .bind(capacity_total_kw)
        .bind(rust_decimal::Decimal::try_from(installations_per_1000_hh).unwrap_or_default())
        .bind(rust_decimal::Decimal::try_from(penetration_pct).unwrap_or_default())
        .bind(rust_decimal::Decimal::try_from(growth_rate_mom).unwrap_or_default())
        .bind(rust_decimal::Decimal::try_from(growth_rate_yoy).unwrap_or_default())
        .bind(installations_last_30d)
        .bind(installations_last_90d)
        .bind(avg_size.0)
        .bind(rust_decimal::Decimal::try_from(residential_pct).unwrap_or_default())
        .bind(rust_decimal::Decimal::try_from(commercial_pct).unwrap_or_default())
        .bind(rust_decimal::Decimal::try_from(industrial_pct).unwrap_or_default())
        .bind(rust_decimal::Decimal::try_from(rural_pct).unwrap_or_default())
        .bind(local_tariff_avg)
        .bind(market_potential_households)
        .bind(rust_decimal::Decimal::try_from(market_saturation_pct).unwrap_or_default())
        .bind(opportunity_score)
        .bind(competition_density)
        .execute(pool)
        .await?;

        count += 1;
    }

    info!(count, "DG intelligence computation complete");
    Ok(count)
}

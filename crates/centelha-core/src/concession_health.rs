use anyhow::Result;
use chrono::Utc;
use sqlx::PgPool;
use tracing::info;

pub async fn compute_concession_health(pool: &PgPool) -> Result<usize> {
    let today = Utc::now().date_naive();
    info!(%today, "Computing concession health scores");

    let concessions: Vec<(i32, String)> = sqlx::query_as(
        "SELECT id, name FROM centelha.distribution_concessions",
    )
    .fetch_all(pool)
    .await?;

    let mut count = 0usize;

    for (concession_id, _name) in &concessions {
        // Latest DEC/FEC values
        let outage: Option<(
            Option<rust_decimal::Decimal>,
            Option<rust_decimal::Decimal>,
            Option<rust_decimal::Decimal>,
            Option<rust_decimal::Decimal>,
        )> = sqlx::query_as(
            r#"SELECT dec_hours, fec_count, dec_target, fec_target
               FROM centelha.outage_indicators
               WHERE concession_id = $1
               ORDER BY ts DESC LIMIT 1"#,
        )
        .bind(concession_id)
        .fetch_optional(pool)
        .await?;

        let (dec_actual, fec_actual, dec_target, fec_target) = outage
            .map(|(d, f, dt, ft)| (d, f, dt, ft))
            .unwrap_or((None, None, None, None));

        let dec_compliance = match (&dec_actual, &dec_target) {
            (Some(a), Some(t)) => Some(a <= t),
            _ => None,
        };
        let fec_compliance = match (&fec_actual, &fec_target) {
            (Some(a), Some(t)) => Some(a <= t),
            _ => None,
        };

        // DEC/FEC trend: compare last 3 months average vs prior 3 months
        let recent_avg: Option<(Option<rust_decimal::Decimal>, Option<rust_decimal::Decimal>)> =
            sqlx::query_as(
                r#"SELECT AVG(dec_hours), AVG(fec_count)
                   FROM centelha.outage_indicators
                   WHERE concession_id = $1
                   AND ts >= NOW() - INTERVAL '3 months'"#,
            )
            .bind(concession_id)
            .fetch_optional(pool)
            .await?;

        let prior_avg: Option<(Option<rust_decimal::Decimal>, Option<rust_decimal::Decimal>)> =
            sqlx::query_as(
                r#"SELECT AVG(dec_hours), AVG(fec_count)
                   FROM centelha.outage_indicators
                   WHERE concession_id = $1
                   AND ts >= NOW() - INTERVAL '6 months'
                   AND ts < NOW() - INTERVAL '3 months'"#,
            )
            .bind(concession_id)
            .fetch_optional(pool)
            .await?;

        let dec_trend = compute_trend(
            recent_avg.as_ref().and_then(|r| r.0),
            prior_avg.as_ref().and_then(|p| p.0),
        );
        let fec_trend = compute_trend(
            recent_avg.as_ref().and_then(|r| r.1),
            prior_avg.as_ref().and_then(|p| p.1),
        );

        // DG penetration in this concession
        let dg_stats: (Option<i64>, Option<rust_decimal::Decimal>) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint, SUM(capacity_kw)
               FROM centelha.distributed_generation
               WHERE concession_id = $1"#,
        )
        .bind(concession_id)
        .fetch_one(pool)
        .await?;

        let dg_installations = dg_stats.0.unwrap_or(0) as i32;
        let dg_capacity_kw = dg_stats.1.unwrap_or_default();
        let dg_capacity_mw = dg_capacity_kw / rust_decimal::Decimal::from(1000);

        // DG YoY growth in concession
        let dg_last_year: (Option<i64>,) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint FROM centelha.distributed_generation
               WHERE concession_id = $1
               AND connection_date >= CURRENT_DATE - INTERVAL '2 years'
               AND connection_date < CURRENT_DATE - INTERVAL '1 year'"#,
        )
        .bind(concession_id)
        .fetch_one(pool)
        .await?;

        let dg_this_year: (Option<i64>,) = sqlx::query_as(
            r#"SELECT COUNT(*)::bigint FROM centelha.distributed_generation
               WHERE concession_id = $1
               AND connection_date >= CURRENT_DATE - INTERVAL '1 year'"#,
        )
        .bind(concession_id)
        .fetch_one(pool)
        .await?;

        let dg_growth_rate_yoy = if dg_last_year.0.unwrap_or(0) > 0 {
            ((dg_this_year.0.unwrap_or(0) as f64 - dg_last_year.0.unwrap_or(0) as f64)
                / dg_last_year.0.unwrap_or(1) as f64)
                * 100.0
        } else {
            0.0
        };

        // Scores (simplified heuristics)
        let dec_f = dec_actual
            .as_ref()
            .map(|d| d.to_string().parse::<f64>().unwrap_or(20.0))
            .unwrap_or(20.0);
        let dec_t = dec_target
            .as_ref()
            .map(|d| d.to_string().parse::<f64>().unwrap_or(20.0))
            .unwrap_or(20.0);

        let operational_efficiency = ((1.0 - (dec_f / dec_t.max(1.0)).min(2.0)) * 100.0)
            .clamp(0.0, 100.0) as i16;

        let tariff_adequacy: i16 = 50; // Would need tariff review data
        let investment_adequacy: i16 = 50; // Would need CAPEX data

        let overall_health = ((operational_efficiency as f64 * 0.4
            + tariff_adequacy as f64 * 0.3
            + investment_adequacy as f64 * 0.3) as i16)
            .clamp(0, 100);

        let risk_score = (100 - overall_health).clamp(0, 100);

        // Upsert
        sqlx::query(
            r#"INSERT INTO centelha.concession_intelligence (
                concession_id, computed_date,
                dec_actual, fec_actual, dec_target, fec_target,
                dec_compliance, fec_compliance, dec_trend, fec_trend,
                dg_installations, dg_capacity_mw, dg_growth_rate_yoy,
                tariff_adequacy_score, operational_efficiency_score,
                investment_adequacy_score, overall_health_score, risk_score
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
            ON CONFLICT (concession_id, computed_date) DO UPDATE SET
                dec_actual = EXCLUDED.dec_actual,
                fec_actual = EXCLUDED.fec_actual,
                dec_target = EXCLUDED.dec_target,
                fec_target = EXCLUDED.fec_target,
                dec_compliance = EXCLUDED.dec_compliance,
                fec_compliance = EXCLUDED.fec_compliance,
                dec_trend = EXCLUDED.dec_trend,
                fec_trend = EXCLUDED.fec_trend,
                dg_installations = EXCLUDED.dg_installations,
                dg_capacity_mw = EXCLUDED.dg_capacity_mw,
                dg_growth_rate_yoy = EXCLUDED.dg_growth_rate_yoy,
                tariff_adequacy_score = EXCLUDED.tariff_adequacy_score,
                operational_efficiency_score = EXCLUDED.operational_efficiency_score,
                investment_adequacy_score = EXCLUDED.investment_adequacy_score,
                overall_health_score = EXCLUDED.overall_health_score,
                risk_score = EXCLUDED.risk_score"#,
        )
        .bind(concession_id)
        .bind(today)
        .bind(&dec_actual)
        .bind(&fec_actual)
        .bind(&dec_target)
        .bind(&fec_target)
        .bind(dec_compliance)
        .bind(fec_compliance)
        .bind(&dec_trend)
        .bind(&fec_trend)
        .bind(dg_installations)
        .bind(dg_capacity_mw)
        .bind(rust_decimal::Decimal::try_from(dg_growth_rate_yoy).unwrap_or_default())
        .bind(tariff_adequacy)
        .bind(operational_efficiency)
        .bind(investment_adequacy)
        .bind(overall_health)
        .bind(risk_score)
        .execute(pool)
        .await?;

        count += 1;
    }

    info!(count, "Concession health computation complete");
    Ok(count)
}

fn compute_trend(
    recent: Option<rust_decimal::Decimal>,
    prior: Option<rust_decimal::Decimal>,
) -> String {
    match (recent, prior) {
        (Some(r), Some(p)) => {
            let r_f = r.to_string().parse::<f64>().unwrap_or(0.0);
            let p_f = p.to_string().parse::<f64>().unwrap_or(0.0);
            if p_f == 0.0 {
                "stable".to_string()
            } else {
                let change = (r_f - p_f) / p_f;
                if change < -0.05 {
                    "improving".to_string()
                } else if change > 0.05 {
                    "deteriorating".to_string()
                } else {
                    "stable".to_string()
                }
            }
        }
        _ => "unknown".to_string(),
    }
}

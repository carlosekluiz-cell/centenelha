use anyhow::Result;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PldSummary {
    pub subsystem: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
    pub count: i64,
    pub mean: f64,
    pub median: f64,
    pub std_dev: f64,
    pub min: f64,
    pub max: f64,
    pub p10: f64,
    pub p25: f64,
    pub p75: f64,
    pub p90: f64,
    pub volatility_daily: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubsystemSpread {
    pub date: NaiveDate,
    pub se_co: Option<f64>,
    pub s: Option<f64>,
    pub ne: Option<f64>,
    pub n: Option<f64>,
    pub max_spread: f64,
}

pub struct PldAnalysis;

impl PldAnalysis {
    pub async fn summary(
        pool: &PgPool,
        subsystem: &str,
        date_from: NaiveDate,
        date_to: NaiveDate,
    ) -> Result<PldSummary> {
        info!(%subsystem, %date_from, %date_to, "Computing PLD summary");

        let stats: (
            Option<i64>,
            Option<Decimal>,
            Option<Decimal>,
            Option<Decimal>,
            Option<Decimal>,
        ) = sqlx::query_as(
            r#"SELECT
                COUNT(*)::bigint,
                AVG(pld_brl_mwh),
                STDDEV(pld_brl_mwh),
                MIN(pld_brl_mwh),
                MAX(pld_brl_mwh)
            FROM centelha.energy_prices
            WHERE subsystem = $1
            AND ts >= $2::date AND ts < $3::date + 1"#,
        )
        .bind(subsystem)
        .bind(date_from)
        .bind(date_to)
        .fetch_one(pool)
        .await?;

        let count = stats.0.unwrap_or(0);
        let mean = dec_to_f64(stats.1);
        let std_dev = dec_to_f64(stats.2);
        let min = dec_to_f64(stats.3);
        let max = dec_to_f64(stats.4);

        // Percentiles
        let percentiles: Vec<(Option<Decimal>,)> = sqlx::query_as(
            r#"SELECT percentile_cont(unnest) WITHIN GROUP (ORDER BY pld_brl_mwh)
               FROM centelha.energy_prices,
                    (SELECT unnest(ARRAY[0.10, 0.25, 0.50, 0.75, 0.90])) AS pcts(unnest)
               WHERE subsystem = $1
               AND ts >= $2::date AND ts < $3::date + 1
               GROUP BY unnest
               ORDER BY unnest"#,
        )
        .bind(subsystem)
        .bind(date_from)
        .bind(date_to)
        .fetch_all(pool)
        .await?;

        let p10 = percentiles.first().and_then(|r| r.0).map(|d| dec_to_f64(Some(d))).unwrap_or(0.0);
        let p25 = percentiles.get(1).and_then(|r| r.0).map(|d| dec_to_f64(Some(d))).unwrap_or(0.0);
        let median = percentiles.get(2).and_then(|r| r.0).map(|d| dec_to_f64(Some(d))).unwrap_or(0.0);
        let p75 = percentiles.get(3).and_then(|r| r.0).map(|d| dec_to_f64(Some(d))).unwrap_or(0.0);
        let p90 = percentiles.get(4).and_then(|r| r.0).map(|d| dec_to_f64(Some(d))).unwrap_or(0.0);

        // Daily volatility: std_dev of daily returns
        let daily_vol: Option<(Option<Decimal>,)> = sqlx::query_as(
            r#"WITH daily AS (
                SELECT time_bucket('1 day', ts) AS day, AVG(pld_brl_mwh) AS avg_pld
                FROM centelha.energy_prices
                WHERE subsystem = $1
                AND ts >= $2::date AND ts < $3::date + 1
                GROUP BY day ORDER BY day
            ),
            returns AS (
                SELECT (avg_pld - LAG(avg_pld) OVER (ORDER BY day)) / NULLIF(LAG(avg_pld) OVER (ORDER BY day), 0) AS ret
                FROM daily
            )
            SELECT STDDEV(ret) FROM returns"#,
        )
        .bind(subsystem)
        .bind(date_from)
        .bind(date_to)
        .fetch_optional(pool)
        .await?;

        let volatility_daily = daily_vol
            .and_then(|r| r.0)
            .map(|d| dec_to_f64(Some(d)))
            .unwrap_or(0.0);

        Ok(PldSummary {
            subsystem: subsystem.to_string(),
            date_from,
            date_to,
            count,
            mean,
            median,
            std_dev,
            min,
            max,
            p10,
            p25,
            p75,
            p90,
            volatility_daily,
        })
    }

    /// Analyze spread between subsystems on a given date range
    pub async fn subsystem_spread(
        pool: &PgPool,
        date_from: NaiveDate,
        date_to: NaiveDate,
    ) -> Result<Vec<SubsystemSpread>> {
        let rows: Vec<(
            chrono::DateTime<chrono::Utc>,
            Option<Decimal>,
            Option<Decimal>,
            Option<Decimal>,
            Option<Decimal>,
        )> = sqlx::query_as(
            r#"SELECT
                time_bucket('1 day', ts) AS day,
                AVG(pld_brl_mwh) FILTER (WHERE subsystem = 'SE_CO') AS se_co,
                AVG(pld_brl_mwh) FILTER (WHERE subsystem = 'S') AS s,
                AVG(pld_brl_mwh) FILTER (WHERE subsystem = 'NE') AS ne,
                AVG(pld_brl_mwh) FILTER (WHERE subsystem = 'N') AS n
            FROM centelha.energy_prices
            WHERE ts >= $1::date AND ts < $2::date + 1
            GROUP BY day
            ORDER BY day"#,
        )
        .bind(date_from)
        .bind(date_to)
        .fetch_all(pool)
        .await?;

        let spreads = rows
            .into_iter()
            .map(|(day, se_co, s, ne, n)| {
                let vals: Vec<f64> = [se_co, s, ne, n]
                    .iter()
                    .filter_map(|v| v.map(|d| dec_to_f64(Some(d))))
                    .collect();
                let max_spread = if vals.len() >= 2 {
                    vals.iter().cloned().fold(f64::MIN, f64::max)
                        - vals.iter().cloned().fold(f64::MAX, f64::min)
                } else {
                    0.0
                };
                SubsystemSpread {
                    date: day.date_naive(),
                    se_co: se_co.map(|d| dec_to_f64(Some(d))),
                    s: s.map(|d| dec_to_f64(Some(d))),
                    ne: ne.map(|d| dec_to_f64(Some(d))),
                    n: n.map(|d| dec_to_f64(Some(d))),
                    max_spread,
                }
            })
            .collect();

        Ok(spreads)
    }
}

fn dec_to_f64(d: Option<Decimal>) -> f64 {
    d.map(|v| v.to_string().parse::<f64>().unwrap_or(0.0))
        .unwrap_or(0.0)
}

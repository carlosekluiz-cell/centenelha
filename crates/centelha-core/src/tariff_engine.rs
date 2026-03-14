use anyhow::Result;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use shared_models::energy::TariffStructure;
use sqlx::PgPool;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TariffComparison {
    pub concession_id: i32,
    pub concession_name: String,
    pub consumer_class: String,
    pub tariff_energy: Option<Decimal>,
    pub tariff_tusd: Option<Decimal>,
    pub total_tariff: Option<Decimal>,
}

pub struct TariffEngine;

impl TariffEngine {
    /// Look up the latest tariff for a given concession, class, and subgroup.
    pub async fn lookup(
        pool: &PgPool,
        concession_id: i32,
        class: &str,
        subgroup: Option<&str>,
    ) -> Result<Option<TariffStructure>> {
        let tariff = if let Some(sg) = subgroup {
            sqlx::query_as::<_, TariffStructure>(
                r#"SELECT * FROM centelha.tariff_structure
                   WHERE concession_id = $1
                   AND consumer_class ILIKE $2
                   AND subgroup = $3
                   ORDER BY effective_date DESC
                   LIMIT 1"#,
            )
            .bind(concession_id)
            .bind(format!("%{}%", class))
            .bind(sg)
            .fetch_optional(pool)
            .await?
        } else {
            sqlx::query_as::<_, TariffStructure>(
                r#"SELECT * FROM centelha.tariff_structure
                   WHERE concession_id = $1
                   AND consumer_class ILIKE $2
                   ORDER BY effective_date DESC
                   LIMIT 1"#,
            )
            .bind(concession_id)
            .bind(format!("%{}%", class))
            .fetch_optional(pool)
            .await?
        };

        Ok(tariff)
    }

    /// Compare tariffs across multiple concessions for the same consumer class.
    pub async fn compare_tariffs(
        pool: &PgPool,
        concession_ids: &[i32],
        class: &str,
    ) -> Result<Vec<TariffComparison>> {
        let mut comparisons = Vec::new();

        for &cid in concession_ids {
            let row: Option<(i32, String, Option<String>, Option<Decimal>, Option<Decimal>)> =
                sqlx::query_as(
                    r#"SELECT
                        t.concession_id,
                        c.name,
                        t.consumer_class,
                        t.tariff_energy,
                        t.tariff_tusd
                    FROM centelha.tariff_structure t
                    JOIN centelha.distribution_concessions c ON c.id = t.concession_id
                    WHERE t.concession_id = $1
                    AND t.consumer_class ILIKE $2
                    ORDER BY t.effective_date DESC
                    LIMIT 1"#,
                )
                .bind(cid)
                .bind(format!("%{}%", class))
                .fetch_optional(pool)
                .await?;

            if let Some((concession_id, name, consumer_class, energy, tusd)) = row {
                let total = match (energy, tusd) {
                    (Some(e), Some(t)) => Some(e + t),
                    (Some(e), None) => Some(e),
                    (None, Some(t)) => Some(t),
                    _ => None,
                };
                comparisons.push(TariffComparison {
                    concession_id,
                    concession_name: name,
                    consumer_class: consumer_class.unwrap_or_default(),
                    tariff_energy: energy,
                    tariff_tusd: tusd,
                    total_tariff: total,
                });
            }
        }

        comparisons.sort_by(|a, b| a.total_tariff.cmp(&b.total_tariff));
        Ok(comparisons)
    }
}

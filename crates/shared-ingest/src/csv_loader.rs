use anyhow::Result;
use sqlx::PgPool;
use tracing::{info, warn};

/// Normalize Brazilian decimal format: "1.234,56" → "1234.56"
pub fn normalize_brazilian_decimal(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // If it contains comma as decimal separator (Brazilian format)
    if trimmed.contains(',') {
        // Remove dots (thousands separator), replace comma with dot (decimal separator)
        trimmed.replace('.', "").replace(',', ".")
    } else {
        trimmed.to_string()
    }
}

/// Parse a Brazilian decimal string into f64
pub fn parse_brazilian_decimal(s: &str) -> Option<f64> {
    let normalized = normalize_brazilian_decimal(s);
    if normalized.is_empty() {
        return None;
    }
    normalized.parse().ok()
}

pub struct BulkCsvLoader {
    pool: PgPool,
    batch_size: usize,
}

impl BulkCsvLoader {
    pub fn new(pool: PgPool, batch_size: usize) -> Self {
        Self {
            pool,
            batch_size: batch_size.max(100),
        }
    }

    /// Load CSV bytes into a table using batched INSERT statements.
    /// `column_map` maps CSV header names to SQL column names.
    /// `transform` is called per-row to allow value transformations.
    pub async fn load_csv<F>(
        &self,
        csv_data: &[u8],
        table: &str,
        columns: &[&str],
        csv_columns: &[&str],
        transform: F,
    ) -> Result<usize>
    where
        F: Fn(&str, &str) -> String,
    {
        let mut reader = csv::ReaderBuilder::new()
            .flexible(true)
            .has_headers(true)
            .from_reader(csv_data);

        let headers = reader.headers()?.clone();
        let col_indices: Vec<Option<usize>> = csv_columns
            .iter()
            .map(|name| headers.iter().position(|h| h == *name))
            .collect();

        let mut total_rows = 0usize;
        let mut batch_values: Vec<String> = Vec::with_capacity(self.batch_size);

        for result in reader.records() {
            let record = match result {
                Ok(r) => r,
                Err(e) => {
                    warn!("Skipping malformed CSV row: {}", e);
                    continue;
                }
            };

            let values: Vec<String> = col_indices
                .iter()
                .zip(columns.iter())
                .map(|(idx, col_name)| {
                    let raw = idx.and_then(|i| record.get(i)).unwrap_or("");
                    let transformed = transform(col_name, raw);
                    if transformed.is_empty() {
                        "NULL".to_string()
                    } else {
                        // Escape single quotes for SQL
                        format!("'{}'", transformed.replace('\'', "''"))
                    }
                })
                .collect();

            batch_values.push(format!("({})", values.join(",")));

            if batch_values.len() >= self.batch_size {
                let inserted = self.flush_batch(table, columns, &batch_values).await?;
                total_rows += inserted;
                batch_values.clear();
            }
        }

        // Flush remaining
        if !batch_values.is_empty() {
            let inserted = self.flush_batch(table, columns, &batch_values).await?;
            total_rows += inserted;
        }

        info!(total_rows, table, "CSV bulk load complete");
        Ok(total_rows)
    }

    async fn flush_batch(
        &self,
        table: &str,
        columns: &[&str],
        values: &[String],
    ) -> Result<usize> {
        if values.is_empty() {
            return Ok(0);
        }

        let cols = columns.join(",");
        let vals = values.join(",");
        let sql = format!("INSERT INTO {} ({}) VALUES {} ON CONFLICT DO NOTHING", table, cols, vals);

        let result = sqlx::query(&sql).execute(&self.pool).await?;
        Ok(result.rows_affected() as usize)
    }
}

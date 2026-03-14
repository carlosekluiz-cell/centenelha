use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub per_page: i64,
}

impl Pagination {
    pub fn new(page: Option<i64>, per_page: Option<i64>) -> Self {
        Self {
            page: page.unwrap_or(1).max(1),
            per_page: per_page.unwrap_or(25).clamp(1, 100),
        }
    }

    pub fn offset(&self) -> i64 {
        (self.page - 1) * self.per_page
    }

    pub fn limit(&self) -> i64 {
        self.per_page
    }
}

/// Build a bulk INSERT VALUES clause for N rows with M columns.
/// Returns something like: ($1,$2,$3),($4,$5,$6),...
pub fn bulk_insert_placeholders(rows: usize, cols: usize) -> String {
    let mut parts = Vec::with_capacity(rows);
    for row in 0..rows {
        let base = row * cols;
        let params: Vec<String> = (1..=cols).map(|c| format!("${}", base + c)).collect();
        parts.push(format!("({})", params.join(",")));
    }
    parts.join(",")
}

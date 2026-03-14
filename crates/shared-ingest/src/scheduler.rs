use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestionSchedule {
    pub name: String,
    pub interval_seconds: i64,
    pub last_run: Option<DateTime<Utc>>,
    pub last_status: Option<IngestionStatus>,
    pub last_row_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IngestionStatus {
    Success,
    Failed(String),
    Running,
}

impl IngestionSchedule {
    pub fn new(name: &str, interval_seconds: i64) -> Self {
        Self {
            name: name.to_string(),
            interval_seconds,
            last_run: None,
            last_status: None,
            last_row_count: None,
        }
    }

    /// Check if this schedule is due for execution.
    pub fn is_due(&self) -> bool {
        match self.last_run {
            None => true,
            Some(last) => {
                let elapsed = Utc::now() - last;
                elapsed >= Duration::seconds(self.interval_seconds)
            }
        }
    }

    pub fn mark_running(&mut self) {
        self.last_status = Some(IngestionStatus::Running);
    }

    pub fn mark_success(&mut self, row_count: usize) {
        self.last_run = Some(Utc::now());
        self.last_status = Some(IngestionStatus::Success);
        self.last_row_count = Some(row_count);
    }

    pub fn mark_failed(&mut self, error: String) {
        self.last_run = Some(Utc::now());
        self.last_status = Some(IngestionStatus::Failed(error));
    }
}

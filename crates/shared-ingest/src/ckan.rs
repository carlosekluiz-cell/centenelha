use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub struct CkanClient {
    base_url: String,
    http: Client,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatastoreResult {
    pub records: Vec<serde_json::Value>,
    pub total: u64,
    pub fields: Vec<DatastoreField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatastoreField {
    pub id: String,
    #[serde(rename = "type")]
    pub field_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub title: Option<String>,
    pub resources: Vec<Resource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub name: Option<String>,
    pub url: Option<String>,
    pub format: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CkanResponse<T> {
    success: bool,
    result: T,
}

#[derive(Debug, Deserialize)]
struct DatastoreRawResult {
    records: Vec<serde_json::Value>,
    total: Option<u64>,
    fields: Option<Vec<DatastoreField>>,
}

impl CkanClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http: Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()
                .expect("Failed to build HTTP client"),
        }
    }

    pub async fn package_list(&self) -> Result<Vec<String>> {
        let url = format!("{}/api/3/action/package_list", self.base_url);
        let resp: CkanResponse<Vec<String>> = self.http.get(&url).send().await?.json().await?;
        if !resp.success {
            anyhow::bail!("CKAN package_list failed");
        }
        info!(count = resp.result.len(), "Fetched package list");
        Ok(resp.result)
    }

    pub async fn package_show(&self, id: &str) -> Result<Package> {
        let url = format!("{}/api/3/action/package_show?id={}", self.base_url, id);
        let resp: CkanResponse<Package> = self.http.get(&url).send().await?.json().await?;
        if !resp.success {
            anyhow::bail!("CKAN package_show failed for {}", id);
        }
        info!(package_id = id, resources = resp.result.resources.len(), "Fetched package");
        Ok(resp.result)
    }

    pub async fn datastore_search(
        &self,
        resource_id: &str,
        filters: Option<&serde_json::Value>,
        limit: u32,
        offset: u32,
    ) -> Result<DatastoreResult> {
        let mut url = format!(
            "{}/api/3/action/datastore_search?resource_id={}&limit={}&offset={}",
            self.base_url, resource_id, limit, offset
        );

        if let Some(f) = filters {
            url.push_str(&format!("&filters={}", serde_json::to_string(f)?));
        }

        let resp: CkanResponse<DatastoreRawResult> = self.http.get(&url).send().await?.json().await?;
        if !resp.success {
            anyhow::bail!("CKAN datastore_search failed for resource {}", resource_id);
        }

        Ok(DatastoreResult {
            records: resp.result.records,
            total: resp.result.total.unwrap_or(0),
            fields: resp.result.fields.unwrap_or_default(),
        })
    }

    pub async fn datastore_search_sql(&self, sql: &str) -> Result<DatastoreResult> {
        let url = format!("{}/api/3/action/datastore_search_sql", self.base_url);
        let resp: CkanResponse<DatastoreRawResult> = self
            .http
            .get(&url)
            .query(&[("sql", sql)])
            .send()
            .await?
            .json()
            .await?;

        if !resp.success {
            anyhow::bail!("CKAN datastore_search_sql failed");
        }

        Ok(DatastoreResult {
            records: resp.result.records,
            total: resp.result.total.unwrap_or(0),
            fields: resp.result.fields.unwrap_or_default(),
        })
    }

    pub async fn download_csv(&self, url: &str) -> Result<Vec<u8>> {
        info!(url, "Downloading CSV");
        let resp = self.http.get(url).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("CSV download failed with status {}", resp.status());
        }
        let bytes = resp.bytes().await?.to_vec();
        info!(size_bytes = bytes.len(), "CSV downloaded");
        Ok(bytes)
    }

    /// Paginate through all records in a datastore resource.
    pub async fn datastore_search_all(
        &self,
        resource_id: &str,
        filters: Option<&serde_json::Value>,
        page_size: u32,
    ) -> Result<Vec<serde_json::Value>> {
        let mut all_records = Vec::new();
        let mut offset: u32 = 0;

        loop {
            let result = self.datastore_search(resource_id, filters, page_size, offset).await?;
            let count = result.records.len();
            all_records.extend(result.records);

            if (count as u32) < page_size {
                break;
            }
            offset += page_size;

            if offset > 1_000_000 {
                warn!("Reached 1M record safety limit for paginated search");
                break;
            }
        }

        info!(total = all_records.len(), "Completed paginated search");
        Ok(all_records)
    }
}

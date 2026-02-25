use crate::models::{Review, SerpApiReviewsResponse};
use crate::service::reviews::ReviewSearch;
use crate::service::http_client::HttpClient;
use async_trait::async_trait;
use log::info;
use std::sync::Arc;

pub struct SerpApiReviewSearch {
    api_key: String,
    http_client: Arc<dyn HttpClient>,
}

impl SerpApiReviewSearch {
    pub fn new(api_key: String, http_client: Arc<dyn HttpClient>) -> Self {
        Self { api_key, http_client }
    }
}

#[async_trait]
impl ReviewSearch for SerpApiReviewSearch {
    async fn fetch_reviews(
        &self,
        data_id: &str,
    ) -> anyhow::Result<Vec<Review>> {
        info!("📝 Fetching reviews...");

        eprintln!("DEBUG: Fetching reviews for data_id: {}", data_id);

        let params = vec![
            ("engine", "google_maps_reviews"),
            ("data_id", data_id),
            ("api_key", &self.api_key),
            ("hl", "en"),
            ("sort_by", "newestFirst"),
        ];

        let response = self.http_client.get("https://serpapi.com/search", &params).await?;

        eprintln!("DEBUG: Got reviews response with status: {}", response.status);

        if response.status != 200 {
            anyhow::bail!("SerpAPI reviews error ({}): {}", response.status, response.body);
        }

        eprintln!("DEBUG: Parsing reviews JSON...");
        let data: SerpApiReviewsResponse = serde_json::from_str(&response.body)?;
        eprintln!("DEBUG: Successfully parsed reviews JSON");

        let reviews = data.reviews.unwrap_or_default();
        info!("✅ Retrieved {} reviews", reviews.len());

        Ok(reviews)
    }
}

use crate::models::{Place, SerpApiSearchResponse};
use crate::service::search::RestaurantSearch;
use crate::service::http_client::HttpClient;
use async_trait::async_trait;
use log::{debug, info};
use crate::get_auto_location;
use std::sync::Arc;

pub struct SerpApiSearch {
    api_key: String,
    http_client: Arc<dyn HttpClient>,
}

impl SerpApiSearch {
    pub fn new(api_key: String, http_client: Arc<dyn HttpClient>) -> Self {
        Self { api_key, http_client }
    }
}

#[async_trait]
impl RestaurantSearch for SerpApiSearch {
    async fn search_restaurants(
        &self,
        query: &str,
    ) -> anyhow::Result<Vec<Place>> {
        // Try to get automatic location, use default if it fails
        info!("🌍 Detecting your location...");
        let (location, _location_name) = match get_auto_location().await {
            Ok(loc) => {
                info!("✅ Location detected: {}", loc.1);
                loc
            }
            Err(e) => {
                info!("⚠️  Could not detect location ({}), using search without specific location", e);
                // Empty location will let SerpAPI use default or query-based location
                (String::new(), String::from("Default"))
            }
        };

        info!("🔍 Searching for restaurants...");

        let mut params = vec![
            ("engine", "google_maps"),
            ("q", query),
            ("type", "search"),
            ("api_key", &self.api_key),
        ];

        // Only add location if we have one
        if !location.is_empty() {
            params.push(("ll", &location));
        }

        eprintln!("DEBUG: Sending request to SerpAPI...");
        eprintln!("DEBUG: Query = '{}', Location = '{}'", query, location);

        let response = self.http_client.get("https://serpapi.com/search", &params).await?;

        eprintln!("DEBUG: Got response with status: {}", response.status);
        eprintln!("DEBUG: Response text length: {}", response.body.len());

        if response.status != 200 {
            anyhow::bail!("SerpAPI error ({}): {}", response.status, response.body);
        }

        debug!("DEBUG - API Response:\n{}\n", response.body);

        let data: SerpApiSearchResponse = serde_json::from_str(&response.body)?;

        let places = data.local_results.unwrap_or_default();

        info!("✅ Found {} restaurants", places.len());
        Ok(places)
    }
}

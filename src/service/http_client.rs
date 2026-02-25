use async_trait::async_trait;
use anyhow::Result;

#[async_trait]
pub trait HttpClient: Send + Sync {
    async fn get(&self, url: &str, params: &[(&str, &str)]) -> Result<HttpResponse>;
}

pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

// Make MockHttpClient available for testing (both unit and integration tests)
#[cfg(any(test, feature = "test-helpers"))]
use std::collections::HashMap;

#[cfg(any(test, feature = "test-helpers"))]
pub struct MockHttpClient {
    responses: HashMap<String, HttpResponse>,
}

#[cfg(any(test, feature = "test-helpers"))]
impl MockHttpClient {
    pub fn new() -> Self {
        Self {
            responses: HashMap::new(),
        }
    }

    pub fn with_response(mut self, url: &str, status: u16, body: String) -> Self {
        self.responses.insert(
            url.to_string(),
            HttpResponse { status, body }
        );
        self
    }
}

#[cfg(any(test, feature = "test-helpers"))]
#[async_trait]
impl HttpClient for MockHttpClient {
    async fn get(&self, url: &str, _params: &[(&str, &str)]) -> Result<HttpResponse> {
        match self.responses.get(url) {
            Some(response) => Ok(HttpResponse {
                status: response.status,
                body: response.body.clone(),
            }),
            None => anyhow::bail!("No mock response configured for URL: {}", url),
        }
    }
}

pub struct ReqwestHttpClient {
    client: reqwest::Client,
}

impl ReqwestHttpClient {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .connect_timeout(std::time::Duration::from_secs(10))
            .build()?;
        Ok(Self { client })
    }
}

#[async_trait]
impl HttpClient for ReqwestHttpClient {
    async fn get(&self, url: &str, params: &[(&str, &str)]) -> Result<HttpResponse> {
        let response = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            self.client.get(url).query(params).send()
        )
        .await
        .map_err(|_| anyhow::anyhow!("Request timed out"))?
        .map_err(|e| anyhow::anyhow!("Request failed: {}", e))?;

        let status = response.status().as_u16();

        let body = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            response.text()
        )
        .await
        .map_err(|_| anyhow::anyhow!("Reading response timed out"))?
        .map_err(|e| anyhow::anyhow!("Failed to read response: {}", e))?;

        Ok(HttpResponse { status, body })
    }
}

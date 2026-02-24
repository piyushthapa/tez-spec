pub mod broker;
pub mod session;
pub mod tms;

use serde::{Deserialize, Serialize};
use thiserror::Error;

const DEFAULT_BASE_URL: &str = "https://nepalstock.com/api";

#[derive(Debug, Error)]
pub enum NepseError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Failed to parse response: {0}")]
    Parse(String),

    #[error("HTTP error {0}: {1}")]
    Http(reqwest::StatusCode, String),
}

/// Placeholder response for the market summary endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSummary {
    pub status: String,
}

/// Client for interacting with the NEPSE API.
#[derive(Debug, Clone)]
pub struct NepseClient {
    client: reqwest::Client,
    base_url: String,
}

impl NepseClient {
    /// Create a new `NepseClient` with the default NEPSE base URL.
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: DEFAULT_BASE_URL.to_string(),
        }
    }

    /// Create a new `NepseClient` with a custom base URL.
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.into(),
        }
    }

    /// Fetch the market summary from NEPSE.
    ///
    /// This is a placeholder — the actual endpoint and response shape
    /// will be filled in once the real API is integrated.
    pub async fn get_market_summary(&self) -> Result<MarketSummary, NepseError> {
        let _url = format!("{}/nots/market-summary", self.base_url);

        // TODO: Replace with actual API call
        // let response = self.client.get(&url).send().await?.json::<MarketSummary>().await?;

        Ok(MarketSummary {
            status: "placeholder — API not yet connected".to_string(),
        })
    }
}

impl Default for NepseClient {
    fn default() -> Self {
        Self::new()
    }
}

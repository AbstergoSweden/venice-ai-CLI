pub mod characters;
pub mod chat;
pub mod models;

use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use reqwest::{Client, RequestBuilder, Response};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Clone)]
pub struct VeniceClient {
    pub base_url: String,
    pub client: Client,
}

pub(crate) fn user_agent_value() -> Result<HeaderValue> {
    let ua = format!("venice-cli-rs/{}", env!("CARGO_PKG_VERSION"));
    HeaderValue::from_str(&ua).context("invalid user-agent")
}

pub(crate) fn base_client_builder() -> reqwest::ClientBuilder {
    Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(120))
        .connect_timeout(Duration::from_secs(10))
}

impl VeniceClient {
    /// Execute a request with retry logic
    pub async fn execute_with_retry(&self, request_builder: RequestBuilder) -> Result<Response> {
        const MAX_RETRIES: usize = 3;
        const BASE_DELAY_MS: u64 = 1000; // 1 second

        let mut attempt = 0;
        loop {
            attempt += 1;

            match request_builder.try_clone() {
                Some(builder) => {
                    match builder.send().await {
                        Ok(response) => {
                            // Check if the response indicates a retryable error
                            if response.status().is_server_error()
                                || response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                            {
                                if attempt < MAX_RETRIES {
                                    let delay = BASE_DELAY_MS * (2_u64.pow(attempt as u32 - 1)); // Exponential backoff
                                    eprintln!("Request failed with status {}, retrying in {}ms (attempt {}/{})",
                                             response.status(), delay, attempt, MAX_RETRIES);
                                    sleep(Duration::from_millis(delay)).await;
                                    continue;
                                }
                            } else {
                                // Success or client error (not retryable)
                                return Ok(response);
                            }
                        }
                        Err(e) => {
                            if (e.is_connect() || e.is_timeout()) && attempt < MAX_RETRIES {
                                let delay = BASE_DELAY_MS * (2_u64.pow(attempt as u32 - 1)); // Exponential backoff
                                tracing::warn!(
                                    error = %e,
                                    attempt,
                                    max_retries = MAX_RETRIES,
                                    delay_ms = delay,
                                    "Request failed, retrying"
                                );
                                sleep(Duration::from_millis(delay)).await;
                                continue;
                            }
                            return Err(e.into());
                        }
                    }
                }
                None => {
                    // If we can't clone the request builder, we can't retry
                    return request_builder.send().await.map_err(Into::into);
                }
            }

            if attempt >= MAX_RETRIES {
                break;
            }
        }

        // If we've exhausted retries, make one final attempt
        request_builder.send().await.map_err(Into::into)
    }
    pub fn new(base_url: String, api_key: Option<String>) -> Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, user_agent_value()?);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        if let Some(k) = api_key {
            let v = format!("Bearer {}", k);
            headers.insert(AUTHORIZATION, HeaderValue::from_str(&v)?);
        }

        let client = base_client_builder()
            .default_headers(headers)
            .build()
            .context("failed to build http client")?;

        Ok(Self { base_url, client })
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url.trim_end_matches('/'), path)
    }
}

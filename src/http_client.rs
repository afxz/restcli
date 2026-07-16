use reqwest::Error;
use reqwest::blocking::Client;
use std::time::Instant;

use crate::model::{Header, HttpMethod};

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    pub fn new() -> Self {
        HttpClient {
            client: Client::new(),
        }
    }

    pub fn send_request(
        &self,
        method: &HttpMethod,
        url: &str,
        headers: &[Header],
        body: &str,
    ) -> Result<HttpResponse, HttpError> {
        let start = Instant::now();

        let mut request = match method {
            HttpMethod::GET => self.client.get(url),
            HttpMethod::POST => self.client.post(url),
            HttpMethod::PUT => self.client.put(url),
            HttpMethod::PATCH => self.client.patch(url),
            HttpMethod::DELETE => self.client.delete(url),
            HttpMethod::HEAD => self.client.head(url),
            _ => self.client.get(url),
        };

        for header in headers {
            if !header.key.is_empty() {
                request = request.header(&header.key, &header.value);
            }
        }

        if !body.is_empty() {
            request = request.body(body.to_string());
        }

        let response = request.send().map_err(HttpError::RequestError)?;
        let duration = start.elapsed();

        let status = response.status().as_u16();
        let response_headers: Vec<(String, String)> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body_bytes = response.bytes().map_err(HttpError::RequestError)?;
        let body_str = String::from_utf8_lossy(&body_bytes).to_string();

        Ok(HttpResponse {
            status,
            headers: response_headers,
            body: body_str,
            size: body_bytes.len(),
            time_ms: duration.as_millis() as u64,
        })
    }
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub size: usize,
    pub time_ms: u64,
}

#[derive(Debug)]
pub enum HttpError {
    RequestError(Error),
    InvalidUrl,
    Timeout,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            HttpError::RequestError(e) => write!(f, "Request error: {}", e),
            HttpError::InvalidUrl => write!(f, "Invalid URL"),
            HttpError::Timeout => write!(f, "Request timeout"),
        }
    }
}

impl std::error::Error for HttpError {}

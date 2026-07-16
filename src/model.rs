use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub id: String,
    pub name: String,
    pub method: HttpMethod,
    pub url: String,
    pub headers: Vec<Header>,
    pub body: String,
    pub body_type: BodyType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
    HEAD,
    OPTIONS,
}

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::GET => "GET",
            HttpMethod::POST => "POST",
            HttpMethod::PUT => "PUT",
            HttpMethod::PATCH => "PATCH",
            HttpMethod::DELETE => "DELETE",
            HttpMethod::HEAD => "HEAD",
            HttpMethod::OPTIONS => "OPTIONS",
        }
    }

    pub fn all() -> &'static [HttpMethod] {
        &[
            HttpMethod::GET,
            HttpMethod::POST,
            HttpMethod::PUT,
            HttpMethod::PATCH,
            HttpMethod::DELETE,
            HttpMethod::HEAD,
            HttpMethod::OPTIONS,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Header {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum BodyType {
    None,
    Json,
    FormData,
    Raw,
}

impl BodyType {
    pub fn as_str(&self) -> &'static str {
        match self {
            BodyType::None => "None",
            BodyType::Json => "JSON",
            BodyType::FormData => "Form Data",
            BodyType::Raw => "Raw",
        }
    }

    pub fn all() -> &'static [BodyType] {
        &[BodyType::None, BodyType::Json, BodyType::FormData, BodyType::Raw]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub requests: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct History {
    pub id: String,
    pub method: HttpMethod,
    pub url: String,
    pub status: Option<u16>,
    pub time: u64,
    pub size: usize,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub collections: Vec<Collection>,
    pub requests: Vec<Request>,
    pub history: Vec<History>,
}

impl Default for AppData {
    fn default() -> Self {
        AppData {
            collections: vec![],
            requests: vec![],
            history: vec![],
        }
    }
}

impl Request {
    pub fn new(name: &str) -> Self {
        Request {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            method: HttpMethod::GET,
            url: "http://".to_string(),
            headers: vec![],
            body: "".to_string(),
            body_type: BodyType::None,
        }
    }
}

impl Collection {
    pub fn new(name: &str) -> Self {
        Collection {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            requests: vec![],
        }
    }
}

impl History {
    pub fn new(method: HttpMethod, url: &str) -> Self {
        History {
            id: Uuid::new_v4().to_string(),
            method,
            url: url.to_string(),
            status: None,
            time: 0,
            size: 0,
            created_at: Utc::now(),
        }
    }
}

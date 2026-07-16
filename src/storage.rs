use serde_json::Error as JsonError;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::model::AppData;

pub struct Storage {
    data_path: PathBuf,
}

impl Storage {
    pub fn new(data_path: PathBuf) -> Self {
        Storage { data_path }
    }

    pub fn load(&self) -> Result<AppData, StorageError> {
        if !self.data_path.exists() {
            return Ok(AppData::default());
        }

        let mut file = File::open(&self.data_path).map_err(StorageError::IoError)?;
        let mut content = String::new();
        file.read_to_string(&mut content).map_err(StorageError::IoError)?;

        serde_json::from_str(&content).map_err(StorageError::JsonError)
    }

    pub fn save(&self, data: &AppData) -> Result<(), StorageError> {
        if let Some(parent) = self.data_path.parent() {
            fs::create_dir_all(parent).map_err(StorageError::IoError)?;
        }

        let json = serde_json::to_string_pretty(data).map_err(StorageError::JsonError)?;
        let mut file = File::create(&self.data_path).map_err(StorageError::IoError)?;
        file.write_all(json.as_bytes()).map_err(StorageError::IoError)
    }
}

#[derive(Debug)]
pub enum StorageError {
    IoError(std::io::Error),
    JsonError(JsonError),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            StorageError::IoError(e) => write!(f, "IO error: {}", e),
            StorageError::JsonError(e) => write!(f, "JSON error: {}", e),
        }
    }
}

impl std::error::Error for StorageError {}

pub fn get_default_data_path() -> PathBuf {
    #[cfg(windows)]
    {
        let mut path = dirs::data_local_dir().unwrap_or_else(|| Path::new(".").to_path_buf());
        path.push("restcli");
        path.push("data.json");
        path
    }
    #[cfg(not(windows))]
    {
        let mut path = dirs::data_dir().unwrap_or_else(|| Path::new(".").to_path_buf());
        path.push("restcli");
        path.push("data.json");
        path
    }
}

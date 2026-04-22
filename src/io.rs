use std::{fs, path::Path};

use anyhow::Result;
use serde::de::DeserializeOwned;

pub fn load_json_from_path<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let contents = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&contents)?)
}

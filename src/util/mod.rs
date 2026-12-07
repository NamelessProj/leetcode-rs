use anyhow::{Context, Result};
use serde::de::DeserializeOwned;

pub fn arg<T: DeserializeOwned>(args: &[String], i: usize) -> Result<T> {
    let raw = args.get(i).with_context(|| format!("missing argument #{}", i + 1))?;
    serde_json::from_str(raw).with_context(|| format!("argument #{} is not valid JSON: {raw}", i + 1))
}
use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use std::any::type_name;

pub fn arg<T: DeserializeOwned>(args: &[String], i: usize) -> Result<T> {
    let expected = type_name::<T>();
    let raw = args.get(i).with_context(|| format!("missing argument #{} (expected {expected})", i + 1))?;
    serde_json::from_str(raw).with_context(|| format!("argument #{} could not be parsed as {expected}: {raw}", i + 1))
}
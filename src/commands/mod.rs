pub mod clear;
pub mod list;
pub mod new;
pub mod run;
pub mod test;
pub mod delete;

use anyhow::{Context, Result};
use leetcode_rs::problems::{self, Problem};
use std::path::PathBuf;

fn problems_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src").join("problems")
}

fn find_problem(key: &str) -> Result<&'static Problem> {
    problems::find(key).with_context(|| format!("no problem '{key}'. Try `lc list`"))
}

fn module_name(id: u32, slug: &str) -> String {
    format!("p{id:04}_{}", slug.replace('-', "_"))
}
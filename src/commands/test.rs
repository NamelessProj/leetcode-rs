use super::{find_problem, module_name};
use anyhow::{Context, Result};
use std::process::{self, Command};

pub fn run(key: &str, nocapture: bool) -> Result<()> {
    let problem = find_problem(key)?;
    let filter = format!("problems::{}::", module_name(problem.id, problem.slug));

    let mut cargo = Command::new("cargo");
    cargo.current_dir(env!("CARGO_MANIFEST_DIR")).args(["test", "--lib", &filter]);

    if nocapture {
        cargo.args(["--", "--nocapture"]);
    }

    let status = cargo.status().context("failed to lauch cargo")?;
    if !status.success() {
        process::exit(status.code().unwrap_or(1));
    }

    Ok(())
}
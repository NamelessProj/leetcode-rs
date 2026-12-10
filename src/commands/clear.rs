use super::{ID_DIGITS, problems_dir};
use anyhow::Result;
use std::{fs, path::{Path, PathBuf}};

const EMPTY_REGISTRY: &str = include_str!("../../templates/registry.rs.tpl");

pub fn run(yes: bool) -> Result<()> {
    let dir = problems_dir();
    let files = problem_files(&dir)?;

    if files.is_empty() {
        println!("nothing to clear");
        return Ok(());
    }

    if !yes {
        for f in &files {
            println!("would delete {}", f.display());
        }
        println!("\ndry-run. Re-run with --yes to delete these and reset the registry.");
        return Ok(());
    }

    for f in &files {
        println!("deleting {}", f.display());
        fs::remove_file(f)?;
    }

    fs::write(dir.join("mod.rs"), EMPTY_REGISTRY)?;
    println!("\ncleared {} problem(s). Strat with: lc new 1 two-sum", files.len());
    
    Ok(())
}

fn problem_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| is_problem_file(path))
        .collect();
    files.sort();

    Ok(files)
}

/// Matches "p0001_two_sum.rs", but not "mod.rs"
fn is_problem_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

    name.starts_with('p')
        && name.ends_with(".rs")
        && name.get(1..=ID_DIGITS).is_some_and(|id| id.chars().all(|c| c.is_ascii_digit()))
}
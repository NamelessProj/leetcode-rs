use std::{fs, path::PathBuf};

use anyhow::{Context, Result};

use crate::commands::{find_problem, module_name, problems_dir};

pub fn run(key: &str, yes: bool) -> Result<()> {
    let problem = find_problem(key)?;
    let module = module_name(problem.id, problem.slug);
    let dir = problems_dir();
    let file = dir.join(format!("{module}.rs"));

    if !yes {
        println!("would delete {}", file.display());
        println!("\ndry-run. Re-run with --yes to delete it.");
        return Ok(());
    }

    // Unregister first: if this fails, the solution file is left untouched
    unregister(&dir.join("mod.rs"), &module)?;
    fs::remove_file(&file)?;
    println!("deleted {}", file.display());
    
    Ok(())
}

/// Removes the `pub mod` line and the registry, even if `cargo fmt` split it over several lines
fn unregister(mod_rs: &PathBuf, module: &str) -> Result<()> {
    const ENTRY_END: &str = "},\n";
    let not_found = || format!("{module} not found in the registery");

    let mut source = fs::read_to_string(mod_rs)?
        .replace("\r\n", "\n")
        .replace(&format!("pub mod {module};\n"), "");

    let run = source.find(&format!("{module}::run")).with_context(not_found)?;
    let start = source[..run].rfind("    Problem {").with_context(not_found)?;
    let end = run + source[run..].find(ENTRY_END).with_context(not_found)? + ENTRY_END.len();
    source.replace_range(start..end, "");

    fs::write(mod_rs, source)?;
    
    Ok(())
}
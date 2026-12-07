use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use leetcode_rs::problems;
use std::{fs, path::PathBuf};

#[derive(Parser)]
#[command(name = "lc", about = "My LeetCode solutions in Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List all solved problems
    List,

    /// Run a problem by id or slug. Args are JSON: lc run 1 "[2,7,11,15]" 9
    Run {
        /// Problem id (e.g. 1) or slug (e.g. "two-sum")
        problem: String,

        /// Problem inputs, each one a JSON value
        args: Vec<String>,
    },

    /// Scafold a new problem and register it: lc new 15 three-sum
    New {
        id: u32,

        /// Kebab-case slug, e.g. "three-sum"
        slug: String,
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::List => {
            let mut all: Vec<_> = problems::PROBLEMS.iter().collect();
            all.sort_by_key(|p| p.id);

            for p in all {
                println!("{:>5} {}", p.id, p.slug);
            }
        }
        Cmd::Run {problem, args} => {
            let p = problems::find(&problem).with_context(|| format!("no problem '{problem}'. Try `lc list`"))?;
            println!("{}", (p.run)(&args)?);
        }
        Cmd::New { id, slug } => new_problem(id, &slug)?,
    }

    Ok(())
}

fn new_problem(id: u32, slug: &str) -> Result<()> {
    if !slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        bail!("slug must be kebab-case (lowercase letters, digits, dashes)");
    }

    if problems::PROBLEMS.iter().any(|p| p.id == id) {
        bail!("problem {id} already exists");
    }

    let words:Vec<&str> = slug.split('-').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        bail!("slug needs at least one word");
    }

    let slug = words.join("-");                 // normalized: "test--03" -> "test-03"
    let snake = words.join("_");                // "test_03"
    let module = format!("p{id:04}_{snake}");
    let title = words
        .iter()
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ");                             // "Test 03"

    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src").join("problems");
    let file = dir.join(format!("{module}.rs"));
    if file.exists() {
        bail!("{} already exists", file.display());
    }

    let template = format!(
r#"//! LeetCode {id}: {title}
//! Time: O(?)  Space: O(?)

use crate::util::arg;
use anyhow::Result;

pub fn {snake}(/* inputs */) /* -> Output */ {{
    todo!()
}}

/// CLI: lc run {id} <json args...>
pub fn run(args: &[String]) -> Result<String> {{
    let _ = (arg::<i32>(args, 0)?,); // TODO: parse real inputs and call {snake}
    todo!()
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn example_1() {{
        todo!()
    }}
}}
"#
    );
    fs::write(&file, template)?;

    const MODS_END: &str = "// @mods-end";
    const REGISTRY_END: &str = "    // @registry-end";

    let mod_rs = dir.join("mod.rs");
    let src = fs::read_to_string(&mod_rs)?;
    let src = src
        .replace(MODS_END, &format!("pub mod {module};\n{MODS_END}"))
        .replace(REGISTRY_END, &format!("    Problem {{ id: {id}, slug: \"{slug}\", run: {module}::run }},\n{REGISTRY_END}"));
    fs::write(&mod_rs, src)?;

    println!("created {}", file.display());
    println!("next: cargo watch -x \"test {module}\"    (or: cargo test {module})");

    Ok(())
}

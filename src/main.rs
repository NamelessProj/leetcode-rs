use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use leetcode_rs::problems;
use std::{fs, path::PathBuf, process::{self, Command}};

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

    /// Scafold a new problem and register it: lc new 15 three-sum
    New {
        id: u32,

        /// Kebab-case slug, e.g. "three-sum"
        slug: String,
    },

    /// Run a problem by id or slug. Args are JSON: lc run 1 "[2,7,11,15]" 9
    Run {
        /// Problem id (e.g. 1) or slug (e.g. "two-sum")
        problem: String,

        /// Problem inputs, each one a JSON value
        args: Vec<String>,
    },

    /// Run a problem's tests by id or slug: lc test 1
    Test {
        /// Problem id (e.g. 1) or slug (e.g. two-sum)
        problem: String,

        /// Show println! output from the tests
        #[arg(long, short)]
        nocapture: bool,
    },

    /// Delete all solutions and reset the registry (dry run unless --yes)
    Clear {
        /// Confirm the deletion (without this flag, nothing is removed)
        #[arg(long, short)]
        yes: bool,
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
        Cmd::Test { problem, nocapture } => test_problem(&problem, nocapture)?,
        Cmd::Clear { yes } => clear_problems(yes)?,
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

fn clear_problems(yes: bool) -> Result<()> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src").join("problems");

    let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.len() > 5
                && name.starts_with('p')
                && name.ends_with(".rs")
                && name[1..5].chars().all(|c| c.is_ascii_digit())
        })
        .collect();
    files.sort();

    if files.is_empty() {
        println!("nothing to clear");
        return Ok(());
    }

    for f in &files {
        println!("{} {}", if yes { "deleting" } else { "would delete" }, f.display());
        if yes { fs::remove_file(f)?; }
    }

    if !yes {
        println!("\ndry run. Re-run with --yes to delete these and reset the registry.");
        return Ok(());
    }

    const EMPTY_MOD: &str = r#"//! Problem registry. `lc new <id> <slug>` edits the marked lines below automatically.

use anyhow::Result;

pub struct Problem {
    pub id: u32,
    pub slug: &'static str,
    pub run: fn(&[String]) -> Result<String>,
}

// @mods-end

pub const PROBLEMS: &[Problem] = &[
    // @registry-end
];

pub fn find(key: &str) -> Option<&'static Problem> {
    PROBLEMS.iter().find(|p| p.slug == key || p.id.to_string() == key)
}
"#;

    fs::write(dir.join("mod.rs"), EMPTY_MOD)?;
    println!("\ncleared {} problem(s). Start with: lc new 1 two-sum", files.len());

    Ok(())
}

fn test_problem(key: &str, nocapture: bool) -> Result<()> {
    let p = problems::find(key).with_context(|| format!("no problem '{key}'. Try `lc list`"))?;
    let filter = format!("problems::p{:04}_{}::", p.id, p.slug.replace('-', "_"));

    let mut cmd = Command::new("cargo");
    cmd.current_dir(env!("CARGO_MANIFEST_DIR")).args(["test", "--lib", &filter]);

    if nocapture {
        cmd.args(["--", "--nocapture"]);
    }

    let status = cmd.status().context("failed to launch cargo")?;

    if !status.success() {
        process::exit(status.code().unwrap_or(1));
    }

    Ok(())
}

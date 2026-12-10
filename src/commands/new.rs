use super::{module_name, problems_dir};
use anyhow::{Result, bail};
use leetcode_rs::problems;
use std::{fs, path::Path};

const TEMPLATE: &str = include_str!("../../templates/problem.rs.tpl");
const MODS_END: &str = "// @mods-end";
const REGISTRY_END: &str = "    // @registry-end";

pub fn run(id: u32, slug: &str, description: Option<&str>) -> Result<()> {
    if problems::PROBLEMS.iter().any(|p| p.id == id) {
        bail!("problem {id} already exists");
    }

    let words = parse_slug(slug)?;
    let slug = words.join("-"); // normalized: "test--03" -> "test-03"
    let module = module_name(id, &slug);
    let dir = problems_dir();
    let file = dir.join(format!("{module}.rs"));

    create_file(&file, id, &words, description)?;
    register(&dir.join("mod.rs"), id, &slug, &module, description)?;

    println!("created {}", file.display());
    println!("next: cargo watch -x \"test {module}\"    (or: cargo test {module})"); 

    Ok(())
}

fn parse_slug(slug: &str) -> Result<Vec<&str>> {
    if !slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        bail!("slug must be kebab-case (lowercase letters, digits, dashes)");
    }

    let words: Vec<&str> = slug.split('-').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        bail!("slug needs at least one word");
    }

    Ok(words)
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

fn create_file(file: &Path, id: u32, words: &[&str], description: Option<&str>) -> Result<()> {
    if file.exists() {
        bail!("{} already exists", file.display());
    }

    let title = words.iter().map(|w| capitalize(w)).collect::<Vec<_>>().join(" ");
    let description: String = description.map(|d| d.lines().map(|l| format!("\n//! {l}")).collect()).unwrap_or_default();
    let content = TEMPLATE
        .replace("{{id}}", &id.to_string())
        .replace("{{title}}", &title)
        .replace("{{name}}", &words.join("_"))
        .replace("{{description}}", &description);

    fs::write(file, content)?;

    Ok(())
}

fn register(mod_rs: &Path, id: u32, slug: &str, module: &str, description: Option<&str>) -> Result<()> {
    let entry = format!("    Problem {{ id: {id}, slug: \"{slug}\", description: {description:?}, run: {module}::run }},");
    let source = fs::read_to_string(mod_rs)?
        .replace(MODS_END, &format!("pub mod {module};\n{MODS_END}"))
        .replace(REGISTRY_END, &format!("{entry}\n{REGISTRY_END}"));
    
    fs::write(mod_rs, source)?;
    
    Ok(())
}
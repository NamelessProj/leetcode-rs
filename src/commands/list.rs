use super::ID_DIGITS;
use anyhow::Result;
use leetcode_rs::problems;

pub fn run() -> Result<()> {
    let mut all: Vec<_> = problems::PROBLEMS.iter().collect();

    if all.is_empty() {
        println!("no problems yet: lc new <id> <slug>");
        return Ok(());
    }

    all.sort_by_key(|p| p.id);

    const ID: &str = "ID";
    const SLUG: &str = "SLUG";
    const DESCRIPTION: &str = "DESCRIPTION";

    const MARGIN: usize = 2;

    let width = all.iter().map(|p| p.slug.len()).max().unwrap_or(0).max(SLUG.len());

    println!("{:>ID_DIGITS$}  {:<width$}  {}", ID, SLUG, DESCRIPTION);
    println!("{}", "-".repeat(ID_DIGITS + MARGIN + width + MARGIN + DESCRIPTION.len()));

    for p in &all {
        let desc = p.description.and_then(|d| d.lines().next()).unwrap_or("");
        println!("{:>ID_DIGITS$}  {:<width$}  {}", p.id, p.slug, truncate(desc, 60));
    }

    println!("\n{} problem(s)", all.len());

    Ok(())
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        s.chars().take(max - 3).collect::<String>() + "..."
    }
}
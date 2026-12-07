use anyhow::Result;
use leetcode_rs::problems;

pub fn run() -> Result<()> {
    let mut all: Vec<_> = problems::PROBLEMS.iter().collect();
    all.sort_by_key(|p| p.id);

    for p in all {
        println!("{:>5} {}", p.id, p.slug);
    }

    Ok(())
}
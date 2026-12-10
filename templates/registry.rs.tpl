//! Problem registry. `lc new <id> <slug>` edits the marked lines below automatically.

use anyhow::Result;

pub struct Problem {
    pub id: u32,
    pub slug: &'static str,
    pub description: Option<&'static str>,
    pub run: fn(&[String]) -> Result<String>,
}

// @mods-end

pub const PROBLEMS: &[Problem] = &[
    // @registry-end
];

pub fn find(key: &str) -> Option<&'static Problem> {
    PROBLEMS.iter().find(|p| p.slug == key || p.id.to_string() == key)
}
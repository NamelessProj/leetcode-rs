//! Problem registry. `lc new <id> <slug>` edits the marked lines below automatically.

use anyhow::Result;

pub struct Problem {
    pub id: u32,
    pub slug: &'static str,
    pub description: Option<&'static str>,
    pub run: fn(&[String]) -> Result<String>,
}

pub mod p0001_two_sum;
pub mod p0136_single_number;
pub mod p0268_missing_number;
// @mods-end

pub const PROBLEMS: &[Problem] = &[
    Problem { id: 1, slug: "two-sum", description: Some("Find two indices that add up to target"), run: p0001_two_sum::run },
    Problem { id: 136, slug: "single-number", description: Some("A list of numbers, return the one who doesn't have a twin"), run: p0136_single_number::run },
    Problem { id: 268, slug: "missing-number", description: Some("You get n different numbers from 0 to n, find the one missing"), run: p0268_missing_number::run },
    // @registry-end
];

pub fn find(key: &str) -> Option<&'static Problem> {
    PROBLEMS.iter().find(|p| p.slug == key || p.id.to_string() == key)
}

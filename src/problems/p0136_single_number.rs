//! LeetCode 136: Single Number
//! A list of numbers, return the one who doesn't have a twin
//! Time: O(n)  Space: O(1)

use crate::util::arg;
use anyhow::Result;

pub fn single_number(numbers: Vec<i32>) -> i32 {
    let mut out = 0;
    for n in numbers {
        out ^= n;
    }
    out
}

/// CLI: lc run 136 <json args...>
pub fn run(args: &[String]) -> Result<String> {
    let numbers: Vec<i32> = arg(args, 0)?;
    Ok(format!("{:?}", single_number(numbers)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(single_number(vec![4, 1, 2, 1, 2]), 4);
    }

    #[test]
    fn example_2() {
        assert_eq!(single_number(vec![6, 4, 6]), 4);
    }

    #[test]
    fn example_3() {
        assert_eq!(single_number(vec![4, 1, 2, 5, 1, 2, 4, 5, 8]), 8);
    }
}
//! LeetCode 1: Two Sum
//! Find two indices that add up to target
//! Time: O(n)  Space: O(n)

use std::collections::HashMap;

use crate::util::arg;
use anyhow::Result;

pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut seen = HashMap::new();

    for (i, &n) in nums.iter().enumerate() {
        if let Some(&j) = seen.get(&(target - n)) {
            return vec![j as i32, i as i32];
        }
        seen.insert(n, i);
    }
    vec![]
}

/// CLI: lc run 1 "[2,7,11,15]" 9
pub fn run(args: &[String]) -> Result<String> {
    let nums: Vec<i32> = arg(args, 0)?;
    let target: i32 = arg(args, 1)?;

    Ok(format!("{:?}", two_sum(nums, target)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
    }

    #[test]
    fn example_2() {
        assert_eq!(two_sum(vec![3, 2, 4], 6), vec![1, 2]);
    }

    #[test]
    fn example_3() {
        assert_eq!(two_sum(vec![3, 3], 6), vec![0, 1]);
    }
}

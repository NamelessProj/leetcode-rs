//! LeetCode 268: Missing Number
//! You get n different numbers from 0 to n, find the one missing
//! Time: O(n)  Space: O(1)

use crate::util::arg;
use anyhow::Result;

pub fn missing_number(numbers: Vec<usize>) -> usize {
    let length = numbers.len();
    let mut total = length * (length + 1) / 2;

    for n in numbers {
        total -= n;
    }

    total
}

/// CLI: lc run 268 <json args...>
pub fn run(args: &[String]) -> Result<String> {
    let numbers = arg::<Vec<usize>>(args, 0)?;
    Ok(format!("{:?}", missing_number(numbers)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(missing_number(vec![5, 0, 2, 4, 1]), 3);
    }

    #[test]
    fn example_2() {
        assert_eq!(missing_number(vec![3, 2, 1]), 0);
    }

    #[test]
    fn example_3() {
        assert_eq!(missing_number(vec![1]), 0);
    }

    #[test]
    fn example_4() {
        assert_eq!(missing_number(vec![13, 0, 3, 5, 2, 10, 1, 4, 6, 9, 8, 7, 11]), 12);
    }
}
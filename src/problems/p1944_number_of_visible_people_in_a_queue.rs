//! LeetCode 1944: Number Of Visible People In A Queue
//! People stand in a line, all looking right. You can see someone if everyone between is shorter than both of you.
//! Count how many people each person sees.
//! Time: O(n)  Space: O(n)
//! 
//! Approach: monotonic decreasing stack

use crate::util::arg;
use anyhow::Result;

pub fn number_of_visible_people_in_a_queue(people: Vec<i32>) -> Vec<i32> {
    let mut out = vec![0; people.len()];
    
    // Heights of people still visible from the current position, shortest on top (decreasing from bottom to top).
    let mut stack: Vec<i32> = Vec::new();

    // Walk from back of the queue, so the stack always holds the people to the right of the current person.
    for (i, person) in people.iter().enumerate().rev() {
        let mut seen = 0;

        // Everyone shorter than the current person is visible to them.
        // They're also hidden from everyone further left by this person, so they can be removed for good.
        while stack.last().is_some_and(|n| n < person) {
            seen += 1;
            stack.pop();
        }

        // The first taller person (if any) is also visible, but blocks everyone behind them.
        if !stack.is_empty() {
            seen += 1;
        }

        out[i] = seen;

        // The current person becomes a candidate for those on their left.
        stack.push(*person);
    }

    out
}

/// CLI: lc run 1944 <json args...>
pub fn run(args: &[String]) -> Result<String> {
    let people = arg::<Vec<i32>>(args, 0)?;
    Ok(format!("{:?}", number_of_visible_people_in_a_queue(people)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(number_of_visible_people_in_a_queue(vec![5, 2, 3, 1, 4]), vec![3, 1, 2, 1, 0]);
    }

    #[test]
    fn example_2() {
        assert_eq!(number_of_visible_people_in_a_queue(vec![5, 1, 2, 3, 10]), vec![4, 1, 1, 1, 0]);
    }

    #[test]
    fn single_person() {
        assert_eq!(number_of_visible_people_in_a_queue(vec![7]), vec![0]);
    }

    #[test]
    fn decreasing() {
        assert_eq!(number_of_visible_people_in_a_queue(vec![5, 4, 3, 2, 1]), vec![1, 1, 1, 1, 0]);
    }

    #[test]
    fn increasing() {
        assert_eq!(number_of_visible_people_in_a_queue(vec![1, 2, 3, 4, 5]), vec![1, 1, 1, 1, 0]);
    }
}
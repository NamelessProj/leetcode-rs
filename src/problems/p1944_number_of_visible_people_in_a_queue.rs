//! LeetCode 1944: Number Of Visible People In A Queue
//! People stand in a line, all looking right. You can see someone if everyone between is shorter than both of you.
//! Count how many people each person sees.
//! Time: O(n)  Space: O(n)

use crate::util::arg;
use anyhow::Result;

pub fn number_of_visible_people_in_a_queue(people: Vec<i32>) -> Vec<i32> {
    let mut out = vec![0; people.len()];
    let mut stack: Vec<i32> = Vec::new();

    for i in (0..people.len()).rev() {
        let mut seen = 0;
        let person = people[i];

        while !stack.is_empty() && stack.last().unwrap() < &person {
            seen += 1;
            stack.pop();
        }

        if !stack.is_empty() {
            seen += 1;
        }

        out[i] = seen;
        stack.push(person.to_owned());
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
        assert_eq!(number_of_visible_people_in_a_queue(vec![7]), vec![0]);
    }

    #[test]
    fn example_3() {
        assert_eq!(number_of_visible_people_in_a_queue(vec![5, 4, 3, 2, 1]), vec![1, 1, 1, 1, 0]);
    }

    #[test]
    fn example_4() {
        assert_eq!(number_of_visible_people_in_a_queue(vec![1, 2, 3, 4, 5]), vec![1, 1, 1, 1, 0]);
    }
}
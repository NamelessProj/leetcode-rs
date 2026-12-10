//! LeetCode {{id}}: {{title}}{{description}}
//! Time: O(?)  Space: O(?)

use crate::util::arg;
use anyhow::Result;

pub fn {{name}}(/* inputs */) /* -> Output */ {
    todo!()
}

/// CLI: lc run {{id}} <json args...>
pub fn run(args: &[String]) -> Result<String> {
    let _ = (arg::<i32>(args, 0)?,); // TODO: parse real inputs and call {{name}}
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        todo!()
    }
}
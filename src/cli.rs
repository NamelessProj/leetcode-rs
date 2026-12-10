use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "lc", about = "My LeetCode solutions in Rust", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// List all solved problems
    List,

    /// Scaffold a new problem and register it: lc new 15 three-sum
    New {
        id: u32,

        /// Kebab-case slug, e.g. "three-sum"
        slug: String,

        /// An optional short description of the problem
        #[arg(long, short)]
        description: Option<String>,
    },

    /// Run a problem by id or slug. Args are JSON: lc run 1 "[2,7,11,15]" 9
    Run {
        /// Problem id (e.g. 1) or slug (e.g. "two-sum")
        problem: String,

        /// Problem inputs, each one a JSON value
        args: Vec<String>,
    },

    /// Run a problem's tests by id or slug: lc test 1
    Test {
        /// Problem id (e.g. 1) or slug (e.g. two-sum)
        problem: String,

        /// Show println! output from the tests
        #[arg(long, short)]
        nocapture: bool,
    },

    /// Delete one problem by id or slug (dry run unless --yes)
    Delete {
        /// Problem id (e.g. 1) or slug (e.g. two-sum)
        problem: String,

        /// Confirm the deletion
        #[arg(long, short)]
        yes: bool,
    },

    /// Delete all solutions and reset the registry (dry run unless --yes)
    Clear {
        /// Confirm the deletion (without this flag, nothing is removed)
        #[arg(long, short)]
        yes: bool,
    },
}

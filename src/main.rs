mod cli;
mod commands;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Cmd};

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::List => commands::list::run(),
        Cmd::New { id, slug, description } => commands::new::run(id, &slug, description.as_deref()),
        Cmd::Run { problem, args } => commands::run::run(&problem, &args),
        Cmd::Test { problem, nocapture } => commands::test::run(&problem, nocapture),
        Cmd::Delete { problem, yes } => commands::delete::run(&problem, yes),
        Cmd::Clear { yes } => commands::clear::run(yes),
    }
}

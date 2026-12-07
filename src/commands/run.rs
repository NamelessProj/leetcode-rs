use super::find_problem;
use anyhow::Result;

pub fn run(key: &str, args: &[String]) -> Result<()> {
    let problem = find_problem(key)?;
    println!("{}", (problem.run)(args)?);

    Ok(())
}
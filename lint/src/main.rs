//! The `oml` binary: reads the arguments, runs, prints, and sets the exit code.

use oml::cli::{self, commands};
use oml::error::LintError;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match execute(&args) {
        Ok(outcome) => {
            print!("{}", outcome.out);
            eprint!("{}", outcome.err);
            ExitCode::from(outcome.code)
        }
        Err(LintError::Usage(e)) => {
            let _ = e.print();
            ExitCode::from(e.exit_code() as u8)
        }
        Err(LintError::BadArgument(m)) => {
            eprintln!("oml: {m}\n\nFor more information, try '--help'.");
            ExitCode::from(2)
        }
        Err(e) => {
            eprintln!("oml: {e}");
            ExitCode::from(2)
        }
    }
}

fn execute(args: &[String]) -> Result<commands::Outcome, LintError> {
    let dir = std::env::current_dir().map_err(|e| LintError::Walk(e.to_string()))?;

    commands::execute(&cli::options_for(args, &dir)?, &dir)
}

//! Binary entry point for `app-cli`. All behaviour lives in the library.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match app_cli::execute(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {}", error.message);
            ExitCode::from(u8::try_from(error.exit_code).unwrap_or(1))
        }
    }
}

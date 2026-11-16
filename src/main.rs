//! psh: the pumice shell. Skeleton only: it prints its version and exits.

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("--version" | "-V") => {
            println!("psh (pumice) {VERSION}");
            ExitCode::SUCCESS
        }
        Some(arg) => {
            eprintln!("psh: {arg}: not implemented yet");
            ExitCode::from(2)
        }
        None => ExitCode::SUCCESS,
    }
}

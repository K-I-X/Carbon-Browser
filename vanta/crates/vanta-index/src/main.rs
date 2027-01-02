//! Builds and checks VANTA's index, and can serve it. How it works: `docs/SEARCH.md`.
mod serve;

use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let done = match args.next().as_deref() {
        Some("serve") => serve::run(args),
        _ => Err("vanta-index serve --page\n\nHow it works: docs/SEARCH.md".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

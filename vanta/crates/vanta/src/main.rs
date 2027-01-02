#![windows_subsystem = "windows"]
//! VANTA for Windows.

mod access;
mod app;
mod areas;
mod com;
mod drop;
mod exec;
mod input;
mod interface;
mod keys;
mod log;
mod pages;
mod place;
#[cfg(feature = "qa")]
mod qa;
mod scene;
mod start;
mod thumbs;
mod view;
mod watch;
mod window;

fn main() -> std::process::ExitCode {
    app::main()
}

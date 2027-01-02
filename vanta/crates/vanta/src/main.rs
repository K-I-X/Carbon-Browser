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
mod log;
mod pages;
mod place;
#[cfg(feature = "qa")]
mod qa;
mod route;
mod scene;
mod view;
mod window;

fn main() -> std::process::ExitCode {
    app::main()
}

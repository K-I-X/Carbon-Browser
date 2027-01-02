#![windows_subsystem = "windows"]
//! VANTA for Windows.

mod access;
mod app;
mod areas;
mod com;
mod downloads;
mod drop;
mod exec;
mod input;
mod interface;
mod keys;
mod log;
mod notify;
mod page_menu;
mod pages;
mod pick;
mod place;
#[cfg(feature = "qa")]
mod qa;
mod scene;
mod sealed;
mod search;
mod start;
mod thumbs;
mod tools;
mod view;
mod trail;
mod wallpaper;
mod watch;
mod window;

fn main() -> std::process::ExitCode {
    app::main()
}

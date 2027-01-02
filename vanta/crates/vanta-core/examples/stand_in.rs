//! Writes what the interface's stand-in program (`ui/src/mock`) answers with, so it can't drift from the real lists:
//! `cargo run -p vanta-core --example stand_in` after changing a setting, a command or a search engine.
use vanta_core::{address::Engines, keys, settings, tools};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = settings::Settings::default();
    let all = serde_json::json!({
        "settings": settings::defs(),
        "values": settings.all(),
        "commands": keys::list(&settings),
        "engines": Engines::from(&settings).all(),
        "article": tools::ARTICLE,
    });
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/mock/lists.json");
    Ok(std::fs::write(file, serde_json::to_string_pretty(&all)? + "\n")?)
}

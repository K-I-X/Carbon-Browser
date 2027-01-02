//! For tests that keep lists honest: is this name used anywhere in the program or the interface?
use std::{fs, path::Path, sync::LazyLock};

/// Every source file except the lists themselves, generated types, tests and the interface's stand-in program.
static SOURCES: LazyLock<(String, String)> = LazyLock::new(|| {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut rust, mut script) = (String::new(), String::new());
    collect(&root.join("crates"), &mut rust, &mut script);
    collect(&root.join("ui/src"), &mut rust, &mut script);
    (rust, script)
});

fn collect(folder: &Path, rust: &mut String, script: &mut String) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if !["settings", "gen", "mock", "tests", "target"].contains(&name.as_str()) || path.ends_with("ui/src/settings") {
                collect(&path, rust, script);
            }
        } else if name.ends_with(".rs") {
            // A file's own tests come last and don't count as a use.
            let text = fs::read_to_string(&path).unwrap_or_default();
            let text = text.split("#[cfg(test)]").next().unwrap_or_default();
            // The commands' own list names every one of them, which says nothing; that it reads settings does.
            let list = path.ends_with("vanta-core/src/keys.rs");
            let lines = text.lines().filter(|l| !list || l.contains("keyboard::"));
            add(&lines.collect::<Vec<_>>().join("\n"), rust);
        } else if name.ends_with(".ts") || name.ends_with(".tsx") {
            add(&fs::read_to_string(&path).unwrap_or_default(), script);
        }
    }
}

/// Naming something in a comment isn't using it.
fn add(source: &str, to: &mut String) {
    for line in source.lines().filter(|l| !l.trim_start().starts_with(['/', '*'])) {
        to.push_str(line);
        to.push('\n');
    }
}

/// `section::NAME` as a whole word in Rust.
pub fn constant(name: &str) -> bool {
    let rust = &SOURCES.0;
    let whole = |(at, _): (usize, &str)| !rust[at + name.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_');
    rust.match_indices(name).any(whole)
}

/// `"text"` as a whole string, in Rust or in TypeScript.
pub fn text(text: &str) -> bool {
    let (rust, script) = &*SOURCES;
    ['"', '\'', '`'].iter().map(|q| format!("{q}{text}{q}")).any(|quoted| rust.contains(&quoted) || script.contains(&quoted))
}

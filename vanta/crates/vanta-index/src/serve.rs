//! `vanta-index serve --page` shows the results page on this computer. Without `--page` it is the service that keeps the keys of
//! the providers. How to run both: `docs/SEARCH.md`.
mod http;
mod page;

use page::Page;
use std::{
    env, fs,
    net::TcpListener,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};
use vanta_core::api::Millis;
use vanta_search::{
    index::{Collection, Document, Writer},
    run::Engine,
    sources,
};

const HELP: &str = "\
vanta-index serve --page [--port 8090] [--index vanta-index.db] [--ui vanta/ui/dist] [--offline] [--texts vanta/docs]
                         [--service https://search.example.org]
    The results page on this computer only, at http://localhost:8090/?q=otters
    --offline asks nobody outside. --service asks that one (below) for what needs a key. --texts makes a tiny index from a folder of Markdown files and uses that.";

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> Millis {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as Millis)
}

/// `--name value`, and `--name` alone for the ones in `SWITCHES`.
struct Args(Vec<(String, String)>);
const SWITCHES: &[&str] = &["page", "offline"];
const WITH_VALUE: &[&str] = &["port", "index", "ui", "texts", "service"];

impl Args {
    fn read(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
        let mut out = vec![];
        while let Some(arg) = args.next() {
            let name = arg.strip_prefix("--").unwrap_or_default().to_string();
            let value = match name.as_str() {
                n if SWITCHES.contains(&n) => String::new(),
                n if WITH_VALUE.contains(&n) => args.next().ok_or(format!("{arg} needs a value."))?,
                _ => return Err(format!("{arg} isn't known.\n\n{HELP}")),
            };
            out.push((name, value));
        }
        Ok(Args(out))
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.0.iter().find(|a| a.0 == name).map(|a| a.1.as_str())
    }
}

/// Serves until it is ended. The error is a sentence for the person who started it.
pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let args = Args::read(args)?;
    let port: u16 = args.get("port").map_or(Ok(8090), str::parse).map_err(|_| "--port takes a number up to 65535.")?;
    if args.get("page").is_none() {
        return Err(HELP.into());
    }
    let mut index = PathBuf::from(args.get("index").unwrap_or("vanta-index.db"));
    if let Some(texts) = args.get("texts") {
        index = env::temp_dir().join(format!("vanta-texts-{}.db", std::process::id()));
        index_texts(Path::new(texts), &index)?;
    }
    let setup = sources::Setup { service: args.get("service").unwrap_or_default().into(), ..Default::default() };
    let sources = if args.get("offline").is_some() { vec![] } else { sources::all(&setup) };
    let engine = Arc::new(Engine::new(index.exists().then_some(index.as_path()), sources, Arc::new(sources::net::Client::new())));
    let on = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("Port {port} can't be used: {e}"))?;
    println!("http://localhost:{port}/\n{}", page::holds(&engine));
    let ui = PathBuf::from(args.get("ui").unwrap_or("vanta/ui/dist"));
    serve_page(on, engine, ui, index)
}

fn serve_page(on: TcpListener, engine: Arc<Engine>, ui: PathBuf, index: PathBuf) -> Result<(), String> {
    let port = on.local_addr().map_err(|e| e.to_string())?.port();
    let names = ["localhost", "127.0.0.1"].map(|n| format!("{n}:{port}")).to_vec();
    let page = Page { engine, ui, index, names, mine: Mutex::default(), views: Mutex::default(), begun: Mutex::default() };
    http::listen(on, 300, move |asked, _, stream| page.handle(&asked, stream));
    Ok(())
}

/// A tiny index of the Markdown files in a folder, under the addresses they have on GitHub.
fn index_texts(folder: &Path, to: &Path) -> Result<(), String> {
    let wrong = |e: &dyn std::fmt::Display| format!("{}: {e}", folder.display());
    _ = fs::remove_file(to);
    let mut writer = Writer::open(to).map_err(|e| wrong(&e))?;
    writer.collection(&Collection { id: "texts".into(), name: "VANTA's own documents".into(), licence: "AGPL-3.0".into(), ..Default::default() }).map_err(|e| wrong(&e))?;
    for file in fs::read_dir(folder).map_err(|e| wrong(&e))?.flatten() {
        let (path, name) = (file.path(), file.file_name().to_string_lossy().into_owned());
        if path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| wrong(&e))?;
        // Headings of every level are one kind here.
        let text: Vec<String> = text.lines().map(|l| if l.starts_with('#') { format!("# {}", l.trim_start_matches('#').trim()) } else { l.replace(['`', '*'], "") }).collect();
        let document = Document {
            url: format!("https://github.com/K-I-X/Carbon-Browser/blob/main/vanta/docs/{name}"),
            title: text.first().map(|t| t.trim_start_matches("# ").to_string()).unwrap_or_default(),
            text: text.join("\n"),
            language: Some("en".into()),
            seen: now(),
            collection: "texts".into(),
            site: "VANTA".into(),
            standing: 0.3,
            adult: Some(false),
            ..Document::default()
        };
        writer.add(&document).map_err(|e| wrong(&e))?;
    }
    writer.finish(now()).map_err(|e| wrong(&e))
}

#[cfg(test)]
mod tests;

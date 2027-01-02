//! `vanta-index serve --page` shows the results page on this computer. Without `--page` it is the service that keeps the keys of
//! the providers. How to run both: `docs/SEARCH.md`.
mod http;
pub mod live;
mod page;
mod service;

use page::Page;
use service::{Limits, Service};
use std::{
    env, fs,
    net::{IpAddr, TcpListener},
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
    --offline asks nobody outside. --service asks that one (below) for what needs a key. --texts makes a tiny index
    from a folder of Markdown files and uses that.
vanta-index serve [--port 8091] [--address 127.0.0.1] [--behind-proxy] [--a-minute 20] [--a-day 300] [--all-a-day 1000]
    The service that keeps the keys: VANTA_KEY_BRAVE and VANTA_KEY_OPENVERSE in its environment. The limits are for each
    caller, and for all callers and each provider together. How to run it: docs/SEARCH.md";

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> Millis {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as Millis)
}

/// `--name value`, and `--name` alone for the ones in `SWITCHES`.
struct Args(Vec<(String, String)>);
const SWITCHES: &[&str] = &["page", "offline", "behind-proxy"];
const WITH_VALUE: &[&str] = &["port", "index", "ui", "texts", "service", "address", "a-minute", "a-day", "all-a-day"];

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

    fn number(&self, name: &str, usual: u32) -> Result<u32, String> {
        self.get(name).map_or(Ok(usual), str::parse).map_err(|_| format!("--{name} takes a whole number."))
    }
}

/// Serves until it is ended. The error is a sentence for the person who started it.
pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let args = Args::read(args)?;
    let page = args.get("page").is_some();
    let port: u16 = args.get("port").map_or(Ok(if page { 8090 } else { 8091 }), str::parse).map_err(|_| "--port takes a number up to 65535.")?;
    if !page {
        return serve_keys(&args, port, |name| env::var(name).ok());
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
    http::listen(on, 300, 2 * 1024 * 1024, move |asked, _, stream| page.handle(&asked, stream));
    Ok(())
}

fn serve_keys(args: &Args, port: u16, secret: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    let name = |id: &str| format!("VANTA_KEY_{}", id.to_uppercase());
    let keys = sources::keyed::ids().into_iter().filter_map(|id| Some((secret(&name(&id)).map(|k| k.trim().to_string()).filter(|k| !k.is_empty())?, id)).map(|(k, id)| (id, k)));
    let keys: std::collections::HashMap<String, String> = keys.collect();
    if keys.is_empty() {
        let names: Vec<String> = sources::keyed::ids().iter().map(|id| name(id)).collect();
        return Err(format!("There is no key in the environment: {}.\n\n{HELP}", names.join(" or ")));
    }
    let address: IpAddr = args.get("address").unwrap_or("127.0.0.1").parse().map_err(|_| "--address takes an address like 127.0.0.1.")?;
    let limits = Limits { a_minute: args.number("a-minute", 20)?, a_day: args.number("a-day", 300)?, all_a_day: args.number("all-a-day", 1000)? };
    let on = TcpListener::bind((address, port)).map_err(|e| format!("{address} port {port} can't be used: {e}"))?;
    // All it ever writes down: no question and no caller.
    println!("Listening at {address} port {port}, with keys for {} providers.", keys.len());
    let service = Service::new(keys, limits, args.get("behind-proxy").is_some(), Arc::new(sources::net::Client::for_many()));
    http::listen(on, 200, service::LONGEST_BODY, move |asked, from, stream| service.handle(&asked, from, stream));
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

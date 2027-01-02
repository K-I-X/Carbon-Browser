//! The results page on this computer, answered by the real engine: for building and testing the page without the browser. What
//! belongs to the person (sites, lenses, shortcuts) lasts as long as the server.
use super::{
    http::{self, Asked},
    lock,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    net::TcpStream,
    path::PathBuf,
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};
use vanta_core::{
    address::{Engines, encode, show_text},
    api::{
        address::{Suggestion, SuggestionKind, Suggestions},
        search::{Lens, Results, Search, SearchBoot, SearchCmd, Shortcut, Weighed},
    },
    settings::Settings,
};
use vanta_search::{
    page::{self, Usual},
    rules::{self, Lens as Rule, Rules},
    run::{Engine, OWN, Running, You},
    shortcuts, sources,
};

/// How many pages may be open at once. The oldest one goes.
const MOST_VIEWS: usize = 200;
/// A search that was begun for the first frame waits this long for the page to ask for the rest.
const WAITS: Duration = Duration::from_secs(20);
const NOT_HERE: &str = "That needs the browser itself. This is only the search page.";

pub struct Page {
    pub engine: Arc<Engine>,
    /// The built interface.
    pub ui: PathBuf,
    /// Its folder is where the map lies too.
    pub index: PathBuf,
    /// `localhost:8090`: what the page may be called.
    pub names: Vec<String>,
    pub mine: Mutex<Mine>,
    pub views: Mutex<Vec<(String, Arc<View>)>>,
    pub begun: Mutex<Vec<(Instant, Search, Arc<Live>)>>,
}

/// What the person decided.
#[derive(Default)]
pub struct Mine {
    weights: Vec<Weighed>,
    hidden: Vec<String>,
    lenses: Vec<Lens>,
    followed: Vec<String>,
    shortcuts: Vec<Shortcut>,
    count: u32,
}

/// One open page.
#[derive(Default)]
pub struct View {
    live: Mutex<Option<Arc<Live>>>,
    /// The newest results that weren't sent yet, and how often somebody began to listen: only the last one is meant.
    waiting: Mutex<(Option<String>, u32)>,
    wake: Condvar,
}

/// A search that is under way.
#[derive(Default)]
pub struct Live {
    running: Mutex<Option<Running>>,
    /// The newest results, and the page that wants to hear of newer ones.
    state: Mutex<(Option<Results>, Option<Arc<View>>)>,
    first: Condvar,
}

impl View {
    fn say(&self, results: &Results) {
        let event = json!({"ev": "search.results", "data": results}).to_string();
        // Each one holds everything, so an older one that still waits isn't needed any more.
        lock(&self.waiting).0 = Some(event);
        self.wake.notify_all();
    }

    fn change(&self, live: Option<Arc<Live>>) {
        if let Some(old) = std::mem::replace(&mut *lock(&self.live), live) {
            old.stop();
        }
    }
}

impl Live {
    fn stop(&self) {
        lock(&self.state).1 = None;
        // Dropping it stops it.
        *lock(&self.running) = None;
    }

    /// The first results, which come within milliseconds.
    fn first(&self) -> Option<Results> {
        let (state, _) = self.first.wait_timeout_while(lock(&self.state), Duration::from_secs(5), |s| s.0.is_none()).unwrap_or_else(|e| e.into_inner());
        state.0.clone()
    }
}

#[derive(Deserialize)]
struct Call {
    area: String,
    args: SearchCmd,
}

fn arabic(text: &str) -> bool {
    text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c))
}

fn ok(value: impl Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

impl Page {
    pub fn handle(&self, asked: &Asked, stream: &mut TcpStream) {
        // A website can lead here too, by a link or by giving its own name this computer's address. Neither gets anything.
        let here = asked.header("host").is_some_and(|host| self.names.iter().any(|n| n == host));
        let from_here = asked.header("sec-fetch-site").is_none_or(|site| matches!(site, "same-origin" | "none"));
        let origin = asked.header("origin").is_none_or(|o| self.names.iter().any(|n| o == format!("http://{n}")));
        if !here || !from_here || !origin {
            _ = http::answer(stream, 403, &[], b"This page only answers itself.");
            return;
        }
        // Who closes the line early doesn't want the rest.
        _ = match (asked.method.as_str(), asked.path.as_str()) {
            ("GET", "/") => self.first_frame(asked, stream),
            ("GET", "/events") => self.events(asked, stream),
            ("POST", "/call") => self.call(asked, stream),
            ("GET", path) if path.ends_with(".pmtiles") => self.map(asked, stream),
            ("GET", path) => self.file(path, stream),
            _ => http::answer(stream, 405, &[], b""),
        };
    }

    fn heads(&self, kind: &str) -> Vec<(&'static str, String)> {
        let mut heads = page::headers(sources::PICTURES);
        heads.push(("Content-Type", kind.into()));
        heads
    }

    fn first_frame(&self, asked: &Asked, stream: &mut TcpStream) -> io::Result<()> {
        let search = page::read(&asked.query, &Usual::default(), super::now());
        let own: Vec<_> = lock(&self.mine).shortcuts.iter().map(theirs).collect();
        let mut heads = self.heads("text/html; charset=utf-8");
        if let Some((shortcut, words)) = shortcuts::take(&search.text, &own, arabic(&search.text)) {
            heads.push(("Location", shortcut.go(&words)));
            return http::answer(stream, 302, &heads, b"");
        }
        let Ok(built) = std::fs::read_to_string(self.ui.join("search.html")) else {
            let says = format!("There is no search.html in {}. Build it first: cd vanta/ui && npm ci && npm run build", self.ui.display());
            return http::answer(stream, 503, &self.heads("text/plain; charset=utf-8"), says.as_bytes());
        };
        let you = self.you(&search);
        let results = if search.text.trim().is_empty() {
            None
        } else {
            let live = self.begin(search.clone(), you.clone());
            let results = live.first();
            // The page asks for the same search in a moment and then goes on with this one, so nobody outside is asked twice.
            let mut begun = lock(&self.begun);
            begun.retain(|b| b.0.elapsed() < WAITS);
            begun.push((Instant::now(), search, live));
            results
        };
        let mine = lock(&self.mine);
        let boot = SearchBoot {
            results,
            sources: self.engine.sources(&you),
            settings: Default::default(),
            fixed: vec![],
            space: String::new(),
            spaces: vec![],
            engines: Engines::from(&Settings::load(Default::default())).all().to_vec(),
            lenses: mine.all_lenses().into_iter().filter(|l| l.followed).map(|l| Lens { text: String::new(), ..l }).collect(),
        };
        drop(mine);
        heads.push(("Cache-Control", "no-cache".into()));
        http::answer(stream, 200, &heads, page::fill(&built, &boot).as_bytes())
    }

    fn you(&self, search: &Search) -> You {
        let mine = lock(&self.mine);
        let lens = search.lens.as_ref().and_then(|id| mine.all_lenses().into_iter().find(|l| l.id == *id)).and_then(|l| Rule::read(&l.text).ok());
        You { rules: Rules::new(&mine.weights, &mine.hidden, lens), off: vec![], arabic: arabic(&search.text) }
    }

    fn begin(&self, search: Search, you: You) -> Arc<Live> {
        let live = Arc::new(Live::default());
        let told = live.clone();
        let running = self.engine.start(search, you, move |results| {
            let mut state = lock(&told.state);
            if let Some(view) = &state.1 {
                view.say(&results);
            }
            state.0 = Some(results);
            told.first.notify_all();
        });
        *lock(&live.running) = Some(running);
        live
    }

    fn view(&self, asked: &Asked) -> Option<Arc<View>> {
        let name = asked.query.strip_prefix("view=").filter(|v| (8..=64).contains(&v.len()))?;
        let mut views = lock(&self.views);
        if let Some((_, view)) = views.iter().find(|v| v.0 == name) {
            return Some(view.clone());
        }
        if views.len() >= MOST_VIEWS {
            views.remove(0).1.change(None);
        }
        let view = Arc::new(View::default());
        views.push((name.into(), view.clone()));
        Some(view)
    }

    /// Everything that happens in a view, until the page is gone.
    fn events(&self, asked: &Asked, stream: &mut TcpStream) -> io::Result<()> {
        let Some(view) = self.view(asked) else { return http::answer(stream, 400, &[], b"") };
        let mut heads = self.heads("text/event-stream");
        heads.push(("Cache-Control", "no-store".into()));
        http::head(stream, 200, &heads, None)?;
        let turn = {
            let mut waiting = lock(&view.waiting);
            waiting.1 += 1;
            waiting.1
        };
        view.wake.notify_all();
        loop {
            let waiting = lock(&view.waiting);
            let quiet = |w: &mut (Option<String>, u32)| w.0.is_none() && w.1 == turn;
            let (mut waiting, _) = view.wake.wait_timeout_while(waiting, Duration::from_secs(15), quiet).unwrap_or_else(|e| e.into_inner());
            // The same page listens again on another line.
            if waiting.1 != turn {
                return Ok(());
            }
            let event = waiting.0.take();
            drop(waiting);
            // The empty line tells whether anybody is still there.
            let line = event.as_ref().map_or(":\n\n".into(), |e| format!("data: {e}\n\n"));
            if let Err(gone) = stream.write_all(line.as_bytes()).and_then(|()| stream.flush()) {
                let mut waiting = lock(&view.waiting);
                if waiting.1 == turn {
                    waiting.0 = waiting.0.take().or(event);
                    drop(waiting);
                    view.change(None);
                }
                return Err(gone);
            }
        }
    }

    fn call(&self, asked: &Asked, stream: &mut TcpStream) -> io::Result<()> {
        let view = self.view(asked);
        // Another site can send a form, but never this kind.
        let json = asked.header("content-type").is_some_and(|k| k.starts_with("application/json"));
        let (Some(view), true) = (view, json) else { return http::answer(stream, 400, &[], b"") };
        let mut later = None;
        let said = match serde_json::from_slice::<Call>(&asked.body) {
            Ok(call) if call.area == "search" => self.command(call.args, &view, &mut later),
            Ok(_) => Err("This page may only search.".into()),
            Err(wrong) => Err(format!("This isn't a command: {wrong}")),
        };
        let body = match said {
            Ok(ok) => json!({"ok": ok}),
            Err(err) => json!({"err": err}),
        };
        http::answer(stream, 200, &self.heads("application/json"), body.to_string().as_bytes())?;
        let Some((live, told)) = later else { return Ok(()) };
        // The answer and the events take two lines. What is newer has to arrive later.
        std::thread::sleep(Duration::from_millis(30));
        let mut state = lock(&live.state);
        if let Some(results) = state.0.as_ref().filter(|r| **r != told) {
            view.say(results);
        }
        // Only if nothing newer was asked for in the meantime.
        if lock(&view.live).as_ref().is_some_and(|l| Arc::ptr_eq(l, &live)) {
            state.1 = Some(view.clone());
        }
        Ok(())
    }

    fn command(&self, command: SearchCmd, view: &View, later: &mut Option<(Arc<Live>, Results)>) -> Result<Value, String> {
        let live = || lock(&view.live).clone();
        match command {
            SearchCmd::Run { search } => {
                let at = |begun: &[(Instant, Search, Arc<Live>)]| begun.iter().position(|b| b.1 == search);
                let mut begun = lock(&self.begun);
                let old = at(&begun).map(|n| begun.remove(n).2);
                drop(begun);
                let live = old.unwrap_or_else(|| self.begin(search.clone(), self.you(&search)));
                view.change(Some(live.clone()));
                let results = live.first().ok_or("The search didn't begin.")?;
                *later = Some((live, results.clone()));
                ok(results)
            }
            SearchCmd::Stop => {
                view.change(None);
                ok(())
            }
            SearchCmd::Suggest { text, .. } => ok(self.suggest(text)),
            SearchCmd::Sources => ok(self.engine.sources(&You::default())),
            SearchCmd::Why { url } => ok(live().and_then(|l| lock(&l.running).as_ref().map(|r| r.why(&url))).unwrap_or_default()),
            SearchCmd::CheckLens { text } => ok(rules::check(&text)),
            SearchCmd::TryLens { text } => {
                let lens = read_lens(&text)?;
                ok(live().and_then(|l| lock(&l.running).as_ref().map(|r| r.with_lens(&lens))).unwrap_or_default())
            }
            SearchCmd::FetchLens { .. } => Err("Lenses are fetched by the browser itself. Paste its text here instead.".into()),
            SearchCmd::Save { .. } | SearchCmd::Unsave { .. } | SearchCmd::Compare { .. } | SearchCmd::Bookmark { .. } | SearchCmd::Show { .. } | SearchCmd::Set { .. } => Err(NOT_HERE.into()),
            SearchCmd::Saved => Ok(json!([])),
            // Nothing is collected here.
            SearchCmd::Judge { .. } => ok(()),
            other => lock(&self.mine).change(other),
        }
    }

    fn suggest(&self, text: String) -> Suggestions {
        let own: Vec<_> = lock(&self.mine).shortcuts.iter().map(theirs).collect();
        let to = |words: &str| format!("?q={}", encode(words));
        let line = |kind, title: String, url: String| Suggestion { kind, title, url, shown: String::new(), icon: None, tab: None };
        let words = text.trim();
        let mut items = vec![];
        if let Some((shortcut, words)) = shortcuts::take(words, &own, arabic(words)) {
            let title = if words.is_empty() { shortcut.title.clone() } else { format!("{}: {words}", shortcut.title) };
            let url = shortcut.go(&words);
            items.push(Suggestion { shown: show_text(&url), ..line(SuggestionKind::Go, title, url) });
        } else if !words.is_empty() {
            items.push(line(SuggestionKind::Search, words.into(), to(words)));
            if let Some(sum) = vanta_core::calc::answer(words) {
                items.push(line(SuggestionKind::Answer, sum.text.clone(), sum.text));
            }
            items.extend(self.engine.suggest(words, &You::default()).into_iter().map(|s| line(SuggestionKind::Search, s.clone(), to(&s))));
        }
        Suggestions { text, inline: None, items }
    }

    fn file(&self, path: &str, stream: &mut TcpStream) -> io::Result<()> {
        // Only names as the build makes them, so no path leads out of the folder.
        let name = path.strip_prefix("/assets/").filter(|n| !n.starts_with('.') && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)));
        let Some(body) = name.and_then(|n| std::fs::read(self.ui.join("assets").join(n)).ok()) else { return http::answer(stream, 404, &self.heads("text/plain"), b"") };
        let kind = match path.rsplit('.').next().unwrap_or_default() {
            "js" | "mjs" => "text/javascript",
            "css" => "text/css",
            "woff2" => "font/woff2",
            "svg" => "image/svg+xml",
            "png" => "image/png",
            "webp" => "image/webp",
            "avif" => "image/avif",
            "json" => "application/json",
            _ => "application/octet-stream",
        };
        let mut heads = self.heads(kind);
        // Their names change with what is in them.
        heads.push(("Cache-Control", "max-age=31536000, immutable".into()));
        http::answer(stream, 200, &heads, &body)
    }

    /// The map beside the index. Its format is made to be read in pieces.
    fn map(&self, asked: &Asked, stream: &mut TcpStream) -> io::Result<()> {
        let heads = |kind| self.heads(kind);
        let file = if asked.path.strip_prefix('/') == Some(page::MAP) { File::open(self.index.with_file_name(page::MAP)).ok() } else { None };
        let Some(mut file) = file else { return http::answer(stream, 404, &heads("text/plain"), b"") };
        let size = file.metadata()?.len();
        let Some((from, to)) = asked.header("range").and_then(|r| range(r, size)) else {
            return http::answer(stream, 416, &[heads("text/plain"), vec![("Content-Range", format!("bytes */{size}"))]].concat(), b"");
        };
        let mut part = vec![0; (to - from + 1) as usize];
        file.seek(SeekFrom::Start(from))?;
        file.read_exact(&mut part)?;
        let about = vec![("Content-Range", format!("bytes {from}-{to}/{size}")), ("Accept-Ranges", "bytes".into())];
        http::answer(stream, 206, &[heads("application/octet-stream"), about].concat(), &part)
    }
}

/// The first and the last byte of `bytes=0-99`, at most 4 MB.
fn range(text: &str, size: u64) -> Option<(u64, u64)> {
    let (from, to) = text.strip_prefix("bytes=")?.split_once('-')?;
    let from: u64 = from.parse().ok()?;
    let to = if to.is_empty() { size } else { to.parse().ok()? }.min(size.checked_sub(1)?).min(from.checked_add(4 * 1024 * 1024 - 1)?);
    (from <= to).then_some((from, to))
}

fn read_lens(text: &str) -> Result<Rule, String> {
    Rule::read(text).map_err(|faults| faults.first().map(|(line, what)| format!("Line {line}: {what}")).unwrap_or_default())
}

fn theirs(own: &Shortcut) -> shortcuts::Shortcut {
    let Shortcut { name, title, site, url, .. } = own.clone();
    shortcuts::Shortcut { name, also: vec![], title, site, url }
}

impl Mine {
    fn all_lenses(&self) -> Vec<Lens> {
        let offered = rules::OFFERED.iter().filter_map(|(id, text)| Some(Lens { id: id.to_string(), followed: self.followed.iter().any(|f| f == id), ..lens(text).ok()? }));
        self.lenses.iter().cloned().chain(offered).collect()
    }

    fn change(&mut self, command: SearchCmd) -> Result<Value, String> {
        let clean = |domain: String| domain.trim().trim_start_matches("www.").to_lowercase();
        let weight = |weights: &[Weighed], domain: &str| weights.iter().find(|w| w.domain == domain).map_or(0, |w| w.weight);
        match command {
            SearchCmd::Hide { domain, hide } => {
                let domain = clean(domain);
                let before = weight(&self.weights, &domain);
                self.hidden.retain(|h| *h != domain);
                if hide {
                    self.hidden.push(domain);
                }
                ok(before)
            }
            SearchCmd::Hidden => ok(&self.hidden),
            SearchCmd::Weigh { domain, weight: new } => {
                let domain = clean(domain);
                let before = weight(&self.weights, &domain);
                self.weights.retain(|w| w.domain != domain);
                if new != 0 {
                    self.weights.push(Weighed { domain, weight: new.clamp(-2, 2) });
                }
                ok(before)
            }
            SearchCmd::Weighed => ok(&self.weights),
            SearchCmd::Lenses => ok(self.all_lenses()),
            SearchCmd::SaveLens { id, text } => {
                self.count += 1;
                let id = id.filter(|id| self.lenses.iter().any(|l| l.id == *id)).unwrap_or_else(|| format!("own{}", self.count));
                let new = Lens { id: id.clone(), own: true, followed: true, ..lens(&text)? };
                self.lenses.retain(|l| l.id != id);
                self.lenses.push(new.clone());
                ok(new)
            }
            SearchCmd::FollowLens { id, follow } => {
                self.followed.retain(|f| *f != id);
                if follow {
                    self.followed.push(id);
                }
                ok(())
            }
            SearchCmd::RemoveLens { id } => {
                self.lenses.retain(|l| l.id != id);
                ok(())
            }
            SearchCmd::Shortcuts { text } => {
                let find = text.trim().trim_start_matches('!').to_lowercase();
                let own = self.shortcuts.iter().filter(|s| format!("{} {} {}", s.name, s.title, s.site).to_lowercase().contains(&find)).cloned();
                let all = shortcuts::search(&text, 60).into_iter().map(|s| Shortcut { name: s.name, title: s.title, site: s.site, url: s.url, own: false });
                ok(own.chain(all).take(60).collect::<Vec<_>>())
            }
            SearchCmd::SaveShortcut { mut shortcut, was } => {
                let url = &shortcut.url;
                if !url.starts_with("https://") || url.matches("%s").count() != 1 || show_text(url).is_empty() {
                    return Err("The address begins with https:// and has one %s where the words go.".into());
                }
                let name = shortcut.name.trim().trim_start_matches('!').to_string();
                if name.is_empty() || name.contains(char::is_whitespace) || name.chars().count() > 30 {
                    return Err("A shortcut's name is one word of at most 30 letters.".into());
                }
                self.shortcuts.retain(|s| s.name != name && Some(&s.name) != was.as_ref());
                if shortcut.site.is_empty() {
                    shortcut.site = vanta_core::address::show(url).host;
                }
                self.shortcuts.push(Shortcut { name, own: true, ..shortcut });
                ok(())
            }
            SearchCmd::RemoveShortcut { name } => {
                self.shortcuts.retain(|s| s.name != name);
                ok(())
            }
            _ => Err(NOT_HERE.into()),
        }
    }
}

fn lens(text: &str) -> Result<Lens, String> {
    let read = read_lens(text)?;
    Ok(Lens {
        rules: read.rules(),
        name: read.name,
        about: read.about,
        author: read.author,
        licence: read.licence,
        url: read.homepage,
        text: text.into(),
        ..Lens::default()
    })
}

/// For the log line at the start.
pub fn holds(engine: &Engine) -> String {
    let own = engine.sources(&You::default()).into_iter().find(|s| s.id == OWN);
    own.and_then(|s| s.needs.or(s.holds)).unwrap_or_default()
}

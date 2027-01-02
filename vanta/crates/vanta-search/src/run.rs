//! One search from the question to the last source. VANTA's own index answers first; the sources answer when they can, and
//! what is on the screen by then stays where it is.
use crate::{
    answer,
    index::{Reader, file_type},
    look::{self, Sought},
    rank::{self, Item, Scene},
    rules::{Lens, Rules},
    show,
    source::{Ask, Fetch, Reply, Source},
    sources, spell, suggest,
    understand::{self, Query, Want},
    weights::Factor,
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{RecvTimeoutError, channel},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vanta_core::{
    address::page_key,
    api::{
        Id, Millis,
        search::{Card, Found, Group, Heard, Move, Note, Reason, Results, Safe, Search, SearchKind},
    },
};

/// The id of VANTA's own index among the sources.
pub const OWN: &str = "vanta";
/// So much of what the best result has of the question must a result have too.
const LEAST: f64 = 0.4;
/// How long the first results wait for company. What comes later stands below.
const PATIENCE: Duration = Duration::from_millis(700);
/// A source that hasn't answered by then has given up.
const LAST_CALL: Duration = Duration::from_secs(9);
const ROUNDS: usize = 3;
const REQUESTS: usize = 6;
/// How many late results may still be added to a full page.
const LATE: usize = 5;

fn page_size(kind: SearchKind) -> usize {
    match kind {
        SearchKind::Web => 10,
        SearchKind::Images => 40,
        _ => 20,
    }
}

/// What is the person's own and what they chose.
#[derive(Default, Clone)]
pub struct You {
    pub rules: Rules,
    /// Sources that are switched off, `vanta` too.
    pub off: Vec<Id>,
    /// Reasons and the like are wanted in Arabic.
    pub arabic: bool,
}

/// The search engine: VANTA's index, when there is one, and the sources. One for the whole program.
pub struct Engine {
    index: Option<PathBuf>,
    /// Open readers that nobody uses right now.
    readers: Mutex<Vec<Reader>>,
    sources: Vec<Arc<dyn Source>>,
    fetch: Arc<dyn Fetch>,
    /// What earlier pages of the last search showed, so the next page doesn't show it again.
    pages: Mutex<Pages>,
    holds: Mutex<Option<crate::index::Holds>>,
}

#[derive(Default)]
struct Pages {
    search: Option<Search>,
    shown: Vec<(u32, Vec<String>)>,
}

/// A lock that is still good after a panic elsewhere: what it guards is never left half done.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A search that is under way. Dropping it stops it. Keep it while the page shows the results: it knows why they stand there.
pub struct Running {
    stop: Arc<AtomicBool>,
    work: Arc<Mutex<Option<Work>>>,
}

impl Running {
    /// Late answers are dropped from now on. One that is being told right now may still come.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Why a result stands where it does, strongest reason first.
    pub fn why(&self, url: &str) -> Vec<Reason> {
        lock(&self.work).as_ref().map(|w| w.why(url)).unwrap_or_default()
    }

    /// What a lens would do to the results on the page.
    pub fn with_lens(&self, lens: &Lens) -> Vec<Move> {
        lock(&self.work).as_ref().map(|w| w.with_lens(lens)).unwrap_or_default()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop();
    }
}

fn now() -> Millis {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as Millis)
}

impl Engine {
    /// `index` may be missing or unreadable; then only the sources answer.
    pub fn new(index: Option<&Path>, sources: Vec<Arc<dyn Source>>, fetch: Arc<dyn Fetch>) -> Engine {
        Engine {
            index: index.map(Path::to_path_buf),
            readers: Mutex::default(),
            sources,
            fetch,
            pages: Mutex::default(),
            holds: Mutex::default(),
        }
    }

    /// Does something with a reader of the index. `None` when there is no index.
    pub fn read<T>(&self, with: impl FnOnce(&Reader) -> T) -> Option<Result<T, String>> {
        let path = self.index.as_ref()?;
        let old = lock(&self.readers).pop();
        let reader = match old.map_or_else(|| Reader::open(path), Ok) {
            Ok(reader) => reader,
            Err(trouble) => return Some(Err(trouble.0)),
        };
        let out = with(&reader);
        lock(&self.readers).push(reader);
        Some(Ok(out))
    }

    /// Starts a search. `tell` is called from another thread with all results so far, each time something changed, the
    /// first time within milliseconds and the last time with `done`.
    pub fn start(self: &Arc<Self>, search: Search, you: You, tell: impl Fn(Results) + Send + 'static) -> Running {
        let running = Running { stop: Arc::default(), work: Arc::default() };
        let (engine, stop, work) = (self.clone(), running.stop.clone(), running.work.clone());
        // When the system has no thread left the search stays without an answer, like one that was stopped.
        _ = thread::Builder::new().name("search".into()).spawn(move || engine.search(search, you, &stop, &work, &tell));
        running
    }

    /// What is there without asking anybody outside: for the first frame of the page.
    pub fn at_once(&self, search: Search, you: You) -> Results {
        let mut work = Work::new(search, you, now(), self);
        work.begin(self, &[]);
        work.results.done = true;
        work.results
    }

    /// What to offer while someone types, at most eight, from VANTA's index alone. Nothing leaves the computer.
    pub fn suggest(&self, typed: &str, you: &You) -> Vec<String> {
        if you.off.iter().any(|o| o == OWN) {
            return vec![];
        }
        // An index that can't be read offers nothing; the search itself says what is wrong.
        self.read(|reader| suggest::suggest(reader, typed).unwrap_or_default()).and_then(Result::ok).unwrap_or_default()
    }

    /// The same with what the sources offer. They get to see every letter that is typed, so only when the person switched
    /// that on. Waits for them; `stop` ends it.
    pub fn suggest_outside(&self, typed: &str, language: Option<&str>, you: &You, stop: &AtomicBool) -> Vec<String> {
        let mut out = self.suggest(typed, you);
        let asked = self.sources.iter().map(|s| (s, s.about())).filter(|(_, a)| a.needs.is_none() && !you.off.contains(&a.id));
        let said: Vec<Vec<String>> = thread::scope(|scope| {
            let all: Vec<_> = asked
                .filter_map(|(source, about)| Some((source, about.id, source.suggest(typed, language)?)))
                .filter(|(_, _, request)| request.url.starts_with("https://"))
                .map(|(source, id, request)| scope.spawn(move || self.fetch.fetch(&id, &request, stop).map(|a| source.suggestions(&a)).unwrap_or_default()))
                .collect();
            all.into_iter().filter_map(|t| t.join().ok()).collect()
        });
        // A few of the index stay, then the sources in turn.
        out.truncate(4);
        let most = said.iter().map(Vec::len).max().unwrap_or(0).min(8);
        for text in (0..most).flat_map(|n| said.iter().filter_map(move |s| s.get(n))) {
            let key = crate::words::key(text);
            if out.len() < 8 && text.chars().count() <= 100 && !key.is_empty() && !out.iter().any(|o| crate::words::key(o) == key) {
                out.push(text.clone());
            }
        }
        out
    }

    fn search(&self, search: Search, you: You, stop: &Arc<AtomicBool>, keep: &Mutex<Option<Work>>, tell: &dyn Fn(Results)) {
        let started = Instant::now();
        let mut work = Work::new(search, you, now(), self);
        let (send, answers) = channel();
        // Asked before the index is read: the network is the slow part.
        let asked = self.ask_sources(&work, stop, &send);
        drop(send);
        work.begin(self, &asked);
        let mut waiting = asked.len();
        let publish = |work: Work| {
            let results = work.results.clone();
            *lock(keep) = Some(work);
            if !stop.load(Ordering::Relaxed) {
                tell(results);
            }
        };
        publish(work);
        while waiting > 0 && !stop.load(Ordering::Relaxed) {
            let settled = lock(keep).as_ref().is_none_or(|w| w.settled);
            let until = if settled { LAST_CALL } else { PATIENCE };
            let answer = answers.recv_timeout(until.saturating_sub(started.elapsed()));
            let Some(mut work) = lock(keep).take() else { return };
            let ms = started.elapsed().as_millis() as u32;
            match answer {
                Ok((id, reply)) => {
                    waiting -= 1;
                    work.hear(self, &id, reply, ms);
                    // What came at the same moment is shown at the same moment.
                    while let Ok((id, reply)) = answers.try_recv() {
                        waiting -= 1;
                        work.hear(self, &id, reply, ms);
                    }
                    if waiting == 0 || settled {
                        work.settle(self);
                    }
                }
                Err(RecvTimeoutError::Timeout) if !settled => work.settle(self),
                Err(_) => {
                    waiting = 0;
                    work.give_up(ms);
                    work.settle(self);
                }
            }
            if waiting == 0 {
                work.end();
            }
            publish(work);
        }
    }

    /// Starts a thread for every source that has something to do with the question.
    fn ask_sources(&self, work: &Work, stop: &Arc<AtomicBool>, send: &std::sync::mpsc::Sender<(Id, Result<Reply, String>)>) -> Vec<Asked> {
        let mut out = vec![];
        let goggles = work.you.rules.goggles();
        for source in &self.sources {
            let about = source.about();
            if about.needs.is_some() || !about.kinds.contains(&work.search.kind) || work.you.off.contains(&about.id) {
                continue;
            }
            // Strict also leaves out what nobody judged.
            if work.search.safe == Safe::Strict && !about.filters.iter().any(|f| f == "safe") {
                continue;
            }
            let ask = Ask { search: &work.search, query: &work.query, goggles: &goggles, now: work.now };
            let first = source.ask(&ask, &[]);
            if first.is_empty() {
                continue;
            }
            let cards = source.cards(&ask).into_iter().map(String::from).collect();
            out.push(Asked { id: about.id.clone(), cards, filters: about.filters });
            let (source, fetch, stop, send) = (source.clone(), self.fetch.clone(), stop.clone(), send.clone());
            let (search, query, goggles, now, id) = (work.search.clone(), work.query.clone(), goggles.clone(), work.now, about.id);
            let run = move || {
                let ask = Ask { search: &search, query: &query, goggles: &goggles, now };
                let reply = converse(&*source, &*fetch, &ask, &id, first, &stop);
                // Nobody listens any more when the search was stopped.
                _ = send.send((id, reply));
            };
            _ = thread::Builder::new().name("source".into()).spawn(run);
        }
        out
    }

    /// Every source for the page that lists them, VANTA's own first. Counts the index the first time.
    pub fn sources(&self, you: &You) -> Vec<vanta_core::api::search::Source> {
        let holds = self.holds();
        let on = |id: &str| !you.off.iter().any(|o| o == id);
        let own = vanta_core::api::search::Source {
            id: OWN.into(),
            name: if you.arabic { "فهرس VANTA" } else { "VANTA's own index" }.into(),
            kinds: vec![SearchKind::Web, SearchKind::Images, SearchKind::Videos, SearchKind::News, SearchKind::Maps, SearchKind::Discussions],
            own: true,
            on: on(OWN),
            sees: if you.arabic { "لا أحد. الفهرس على هذا الحاسوب، وكلماتك لا تغادره." } else { "Nobody does. The index is on this computer, and your words don't leave it." }.into(),
            credit: holds.as_ref().map(|h| h.collections.iter().map(|c| c.credit.as_str()).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" · ")).unwrap_or_default(),
            link: String::new(),
            needs: match (&self.index, &holds) {
                (Some(_), Some(_)) => None,
                _ => Some(if you.arabic { "لم يُحمَّل الفهرس بعد." } else { "The index isn't on this computer yet." }.into()),
            },
            holds: holds.map(|h| says(&h, you.arabic)),
            filters: ["date", "language", "region", "safe", "length", "order", "outlet", "size", "shape", "licence"].map(String::from).to_vec(),
        };
        let others = self.sources.iter().map(|s| {
            let about = s.about();
            let says = |text: &str| sources::says(text, you.arabic);
            let (sees, needs, holds) = (says(&about.sees), about.needs.as_deref().map(says), about.holds.as_deref().map(says));
            vanta_core::api::search::Source { on: on(&about.id) && about.needs.is_none(), sees, needs, holds, ..about }
        });
        let map = self.index.as_deref().and_then(|index| crate::page::map(index, you));
        [own].into_iter().chain(others).chain(map).collect()
    }

    pub fn holds(&self) -> Option<crate::index::Holds> {
        if let Some(holds) = lock(&self.holds).clone() {
            return Some(holds);
        }
        let holds = self.read(Reader::holds)?.ok()?.ok()?;
        *lock(&self.holds) = Some(holds.clone());
        Some(holds)
    }

    /// Forgets what the last search showed. For the end of a private window: nothing of it was ever on the disk.
    pub fn forget(&self) {
        *lock(&self.pages) = Pages::default();
    }

    /// Closes the file so that a newer index can take its place, and forgets what was counted.
    pub fn close(&self) {
        lock(&self.readers).clear();
        *lock(&self.holds) = None;
    }
}

fn says(holds: &crate::index::Holds, arabic: bool) -> String {
    let (from, to) = (crate::time::day(holds.oldest), crate::time::day(holds.newest));
    if arabic {
        format!("{} صفحة من {} موقعًا، قُرئت بين {from} و{to}. هذا جزء صغير من الويب.", holds.documents, holds.sites)
    } else {
        format!("{} pages from {} sites, read between {from} and {to}. That is a small part of the web.", holds.documents, holds.sites)
    }
}

struct Asked {
    id: Id,
    cards: Vec<String>,
    filters: Vec<String>,
}

/// Asks one source, in as many rounds as it needs.
pub fn converse(source: &dyn Source, fetch: &dyn Fetch, ask: &Ask, id: &Id, first: Vec<crate::source::Request>, stop: &AtomicBool) -> Result<Reply, String> {
    let (mut next, mut had) = (first, vec![]);
    for _ in 0..ROUNDS {
        for request in next {
            if stop.load(Ordering::Relaxed) || had.len() >= REQUESTS {
                break;
            }
            if !request.url.starts_with("https://") {
                return Err("It may only be asked over https.".into());
            }
            let answer = fetch.fetch(id, &request, stop);
            had.push(if request.spare { answer.unwrap_or_default() } else { answer? });
        }
        next = source.ask(ask, &had);
        if next.is_empty() {
            break;
        }
    }
    source.read(ask, &had)
}

/// The state of one search. Without threads, so a test can play every order of answers.
pub(crate) struct Work {
    search: Search,
    query: Query,
    sought: Sought,
    you: You,
    now: Millis,
    origin: Option<(f64, f64)>,
    /// On the screen, in their places for good.
    shown: Vec<Item>,
    /// Known and not on the screen yet.
    held: Vec<Item>,
    /// On earlier pages.
    before: HashSet<String>,
    hidden: u32,
    lens_left_out: u32,
    undated: u32,
    unsafe_: u32,
    settled: bool,
    pub results: Results,
}

/// Why a result isn't shown.
#[derive(Debug, PartialEq)]
enum Out {
    Hidden,
    Undated,
    Lens,
    Other,
}

impl Work {
    fn new(search: Search, mut you: You, now: Millis, engine: &Engine) -> Work {
        if search.plain {
            you.rules = Rules::default();
        }
        let mut query = understand::read(&search);
        let mut results = Results { search: search.clone(), ..Default::default() };
        let own = !you.off.iter().any(|o| o == OWN);
        let mut origin = None;
        let mut asked = search.clone();
        let sought = own
            .then(|| {
                engine.read(|reader| {
                    if !search.as_typed
                        && let Some(better) = spell::correct(reader, &query)
                    {
                        results.corrected = better.sure;
                        if better.sure {
                            asked.text = better.text.clone();
                            query = understand::read(&asked);
                        }
                        results.spelling = Some(better.text);
                    }
                    origin = origin_of(reader, &query, &search);
                    Sought::new(&query, Some(reader))
                })
            })
            .flatten()
            .and_then(Result::ok)
            .unwrap_or_else(|| Sought::new(&query, None));
        let origin = origin.or_else(|| coordinates(search.near.as_deref()?));
        let page = search.page.max(1);
        let same = Search { page: 0, ..search.clone() };
        let pages = lock(&engine.pages);
        let before = if pages.search.as_ref() == Some(&same) {
            pages.shown.iter().filter(|(p, _)| *p < page).flat_map(|(_, keys)| keys.iter().cloned()).collect()
        } else {
            HashSet::new()
        };
        drop(pages);
        results.notes = query.odd.iter().map(|o| Note { kind: "plain".into(), what: o.clone(), count: 0 }).collect();
        results.notes.extend(query.cut.iter().map(|w| Note { kind: "cut".into(), what: w.clone(), count: 0 }));
        let shown = query.sites.iter().filter(|(site, _)| you.rules.hides(site));
        results.notes.extend(shown.map(|(site, _)| Note { kind: "shown".into(), what: site.clone(), count: 0 }));
        // The sources are asked with the better spelling too.
        let search = asked;
        Work { search, query, sought, you, now, origin, shown: vec![], held: vec![], before, hidden: 0, lens_left_out: 0, undated: 0, unsafe_: 0, settled: false, results }
    }

    fn first_page(&self) -> bool {
        self.search.page <= 1
    }

    fn scene<'a>(&'a self, rules: &'a Rules) -> Scene<'a> {
        Scene {
            query: &self.query,
            sought: &self.sought,
            kind: self.search.kind,
            region: self.search.region.as_deref(),
            origin: self.origin,
            now: self.now,
            rules,
        }
    }

    /// VANTA's own index, and everything that is worked out here.
    fn begin(&mut self, engine: &Engine, asked: &[Asked]) {
        let started = Instant::now();
        if self.first_page() && self.search.kind == SearchKind::Web {
            self.results.answers = answer::worked_out(&self.query, self.now, self.you.arabic);
            self.results.cards = sources::here::cards(&Ask { search: &self.search, query: &self.query, goggles: &[], now: self.now });
        }
        let own = !self.you.off.iter().any(|o| o == OWN);
        let read = if own { engine.read(|reader| self.own(reader)) } else { None };
        if let Some(read) = read {
            let trouble = read.and_then(|r| r.map_err(|t| t.0)).err();
            let count = self.held.len() as u32;
            self.results.sources.push(Heard { source: OWN.into(), ms: Some(started.elapsed().as_millis() as u32), count, trouble });
        }
        for source in asked {
            self.results.sources.push(Heard { source: source.id.clone(), ..Default::default() });
            // The page keeps a place for what was clearly asked for.
            self.results.cards.extend(source.cards.iter().map(|kind| Card { kind: kind.clone(), source: source.id.clone(), ..Default::default() }));
        }
        for name in self.search.filters.keys() {
            let here = own && ["length", "order", "outlet", "size", "shape", "licence"].contains(&name.as_str());
            if !here && !asked.iter().any(|a| a.filters.contains(name)) {
                self.results.notes.push(Note { kind: "filter".into(), what: name.clone(), count: 0 });
            }
        }
        if asked.is_empty() {
            self.settle(engine);
            self.end();
            return;
        }
        // Sure ones don't wait for anybody: the thing itself, and a few with every word.
        self.held.sort_by(|a, b| b.score.total_cmp(&a.score));
        let sure = |item: &Item| item.parts.iter().any(|(f, v)| match f {
            Factor::Official => *v > 0.0,
            Factor::Whole => *v > 0.95 * Factor::Whole.weight(),
            _ => false,
        });
        let first: Vec<usize> = (0..self.held.len().min(6)).filter(|&n| sure(&self.held[n]) || n < 3 && self.held[n].covers > 0.9).collect();
        let first: Vec<Item> = first.into_iter().rev().map(|n| self.held.remove(n)).collect();
        self.place(first, usize::MAX);
        self.write();
    }

    /// The results of VANTA's own index.
    fn own(&mut self, reader: &Reader) -> Result<(), crate::index::Trouble> {
        let found = look::find(reader, &self.query, &self.sought, &self.search, self.search.kind, self.now)?;
        let items = self.judged(reader, found.ids, self.search.kind)?;
        if self.query.from.is_some() || self.query.to.is_some() {
            self.undated = look::left_out(reader, &self.sought, "=undated")?;
        }
        if self.search.safe != Safe::Off {
            self.unsafe_ = look::left_out(reader, &self.sought, "=adult")?;
        }
        if self.first_page() && self.search.kind == SearchKind::Web {
            let top: Vec<&Item> = items.iter().take(5).collect();
            if let Some(passage) = answer::passage(&self.query, &self.sought, &top) {
                self.results.answers.push(passage);
            }
            self.results.about = top.first().and_then(|item| answer::about(item));
            self.results.questions = answer::questions(&self.sought, &items);
            self.results.related = answer::related(reader, &self.query, &self.sought, &items)?;
            for (n, kind) in look::groups(&self.query).into_iter().enumerate() {
                let found = look::find(reader, &self.query, &self.sought, &self.search, kind, self.now)?;
                let mut group = self.judged(reader, found.ids, kind)?;
                group.retain(|i| i.covers > 0.7);
                let mut ids = HashSet::new();
                let found: Vec<Found> = group.iter().filter(|i| ids.insert(i.entry.id)).take(8).map(|i| show::found(i, &self.sought)).collect();
                if found.len() >= if kind == SearchKind::Maps { 1 } else { 2 } {
                    self.results.groups.push(Group { kind, after: n as u32 * 3, items: found });
                }
            }
        }
        // What has its own place isn't shown twice.
        let grouped: HashSet<&str> = self.results.groups.iter().flat_map(|g| &g.items).map(|i| i.url.as_str()).collect();
        self.held = items.into_iter().filter(|i| !grouped.contains(i.entry.url.as_str())).collect();
        // Without the memory of earlier pages (after a restart) they are counted off.
        if !self.first_page() && self.before.is_empty() {
            let skip = (self.search.page as usize - 1) * page_size(self.search.kind);
            self.held = rank::order(std::mem::take(&mut self.held), &[], !self.query.sites.is_empty()).into_iter().skip(skip).collect();
        }
        Ok(())
    }

    /// Reads, judges and checks documents, best first. First by what costs little, then the best of them by their text.
    fn judged(&mut self, reader: &Reader, ids: Vec<i64>, kind: SearchKind) -> Result<Vec<Item>, crate::index::Trouble> {
        /// Texts that are read for one page of results.
        const READ: usize = 70;
        let rules = std::mem::take(&mut self.you.rules);
        let scene = Scene { kind, ..self.scene(&rules) };
        let near = self.near_ids(reader, kind)?;
        let mut items = Vec::with_capacity(ids.len());
        let mut seen = HashSet::new();
        for id in near.into_iter().chain(ids).filter(|id| seen.insert(*id)) {
            if let Some(entry) = reader.entry(id)? {
                let mut item = Item::new(entry, String::new(), OWN.into(), None);
                item.judge(&scene, false);
                items.push(item);
            }
        }
        items.sort_by(|a, b| b.score.total_cmp(&a.score));
        let wanted = READ + page_size(kind) * self.search.page.saturating_sub(1) as usize;
        let mut out: Vec<Item> = vec![];
        let (mut hidden, mut undated, mut lens) = (0, 0, 0);
        let mut items = items.into_iter();
        while out.len() < wanted {
            let mut next: Vec<Item> = items.by_ref().take(wanted - out.len()).collect();
            if next.is_empty() {
                break;
            }
            let texts = next.iter().map(|i| reader.text(i.entry.id)).collect::<Result<_, _>>()?;
            read(&mut next, texts, &scene);
            for item in next {
                match self.out(&item, &rules) {
                    None => _ = rank::merge(&mut out, item),
                    Some(Out::Hidden) => hidden += 1,
                    Some(Out::Undated) => undated += 1,
                    Some(Out::Lens) => lens += 1,
                    Some(Out::Other) => {}
                }
            }
        }
        self.you.rules = rules;
        (self.hidden, self.undated, self.lens_left_out) = (self.hidden + hidden, self.undated + undated, self.lens_left_out + lens);
        out.retain(|i| !self.before.contains(&i.key));
        // What lacks most of what was asked is no result when others have it: `error` alone for `error 1603`. Places are, they
        // seldom name their town.
        let most = if kind == SearchKind::Maps { 0.0 } else { out.iter().map(|i| i.covers).fold(0.0, f64::max) };
        // The index only knows stems, so with `as_typed` it also finds what has nothing of it.
        let bare = self.search.as_typed && self.sought.strong().next().is_some();
        out.retain(|i| i.covers >= most * LEAST && (i.covers > 0.0 || !bare));
        out.sort_by(|a, b| b.score.total_cmp(&a.score));
        Ok(out)
    }

    /// Places close to where the person means that have the words, however unknown they are in the world.
    fn near_ids(&self, reader: &Reader, kind: SearchKind) -> Result<Vec<i64>, crate::index::Trouble> {
        let Some((latitude, longitude)) = self.origin.filter(|_| kind == SearchKind::Maps) else { return Ok(vec![]) };
        let mut around = reader.around(latitude, longitude, 0.12, 20_000)?;
        if around.is_empty() {
            return Ok(vec![]);
        }
        let fitting: HashSet<i64> = look::places(reader, &self.query, &self.sought, &self.search, self.now)?.into_iter().collect();
        around.retain(|p| fitting.contains(&p.0));
        let far = |p: &(i64, f64, f64)| rank::kilometres((latitude, longitude), (p.1, p.2));
        around.sort_by(|a, b| far(a).total_cmp(&far(b)));
        Ok(around.into_iter().take(150).map(|p| p.0).collect())
    }

    /// Checks a result against everything that was demanded. Sources are checked again too: not all do what they were asked.
    fn out(&self, item: &Item, rules: &Rules) -> Option<Out> {
        let (query, entry) = (&self.query, &item.entry);
        let (host, path) = crate::index::site_and_path(&entry.url);
        let on = |(site, start): &(String, String)| {
            (host == *site || host.strip_suffix(site.as_str()).is_some_and(|h| h.ends_with('.'))) && path.to_lowercase().starts_with(&start.to_lowercase())
        };
        if !query.sites.is_empty() && !query.sites.iter().any(on) || query.no_sites.iter().any(on) {
            return Some(Out::Other);
        }
        // Who names a hidden site wants to see it this once.
        if query.sites.is_empty() && rules.hides(&entry.host) {
            return Some(Out::Hidden);
        }
        let ending = file_type(&path);
        if let Some(ending) = &ending
            && (!query.files.is_empty() && !query.files.contains(ending) || query.no_files.contains(ending))
        {
            return Some(Out::Other);
        }
        if let (Some(wanted), Some(is)) = (&query.language, &entry.language)
            && wanted != is
        {
            return Some(Out::Other);
        }
        if query.from.is_some() || query.to.is_some() {
            let Some(date) = entry.date else { return Some(Out::Undated) };
            if query.from.is_some_and(|from| date < from) || query.to.is_some_and(|to| date >= to) {
                return Some(Out::Other);
            }
        }
        if !item.allows(&self.sought) || !filtered(item, &self.search) {
            return Some(Out::Other);
        }
        item.ruled.as_ref().is_some_and(|r| r.discard).then_some(Out::Lens)
    }

    /// A source answered.
    fn hear(&mut self, engine: &Engine, id: &Id, reply: Result<Reply, String>, ms: u32) {
        let heard = self.results.sources.iter_mut().find(|h| h.source == *id);
        let (reply, trouble) = match reply {
            Ok(reply) => (reply, None),
            Err(trouble) => (Reply::default(), Some(sources::says(&trouble, self.you.arabic))),
        };
        if let Some(heard) = heard {
            *heard = Heard { source: id.clone(), ms: Some(ms), count: reply.items.len() as u32, trouble: trouble.clone() };
        }
        let rules = std::mem::take(&mut self.you.rules);
        let kind = self.search.kind;
        let standing = |found: &Found| {
            let host = crate::index::site_and_path(&found.url).0;
            engine.read(|r| r.site_standing(&host).ok().flatten().or_else(|| r.site_standing(rank::family(&host)).ok().flatten()))?.ok()?
        };
        for (n, found) in reply.items.iter().take(100).enumerate().filter(|(_, f)| good(&f.url)) {
            let mut item = Item::from(found, kind, id.clone(), n, standing(found));
            if self.before.contains(&item.key) {
                continue;
            }
            item.judge(&self.scene(&rules), true);
            match self.out(&item, &rules) {
                Some(Out::Hidden) => self.hidden += 1,
                Some(Out::Undated) => self.undated += 1,
                Some(Out::Lens) => self.lens_left_out += 1,
                Some(Out::Other) => {}
                // Already on the screen: it says so there and stays in its place.
                None if self.shown.iter().any(|s| rank::same(s, &item)) => _ = rank::merge(&mut self.shown, item),
                None => {
                    if !rank::merge(&mut self.held, item) {
                        // Found twice, so it is worth more now.
                        let mut held = std::mem::take(&mut self.held);
                        held.iter_mut().filter(|i| i.sources.iter().any(|s| s.0 == *id)).for_each(|i| i.judge(&self.scene(&rules), true));
                        self.held = held;
                    }
                }
            }
        }
        self.you.rules = rules;
        self.results.more |= reply.more;
        self.results.notes.extend(reply.notes);

        for card in &mut self.results.cards {
            if card.source == *id && card.data.is_null() && !reply.cards.iter().any(|c| c.kind == card.kind) {
                card.gap = Some(trouble.clone().unwrap_or_else(|| sources::says("It had nothing for this.", self.you.arabic)));
            }
        }
        for card in reply.cards {
            let gap = card.gap.as_deref().map(|g| sources::says(g, self.you.arabic));
            let card = Card { source: id.clone(), gap, ..card };
            match self.results.cards.iter_mut().find(|c| c.kind == card.kind && (c.source == *id && c.data.is_null())) {
                Some(place) => *place = card,
                None => self.results.cards.push(card),
            }
        }
        if !self.first_page() {
            return;
        }
        for answer in reply.answers {
            if !self.results.answers.iter().any(|a| a.kind == answer.kind && a.text == answer.text) {
                let shown = vanta_core::address::show(&answer.url);
                self.results.answers.push(vanta_core::api::search::Answer { source: id.clone(), shown, ..answer });
            }
        }
        if self.results.about.is_none() {
            self.results.about = reply.about.map(|a| vanta_core::api::search::About { source: id.clone(), ..a });
        }
        for mut question in reply.questions {
            question.answer.source = id.clone();
            question.answer.shown = vanta_core::address::show(&question.answer.url);
            if self.results.questions.len() < 8 && !self.results.questions.iter().any(|q| q.question == question.question) {
                self.results.questions.push(question);
            }
        }
        for related in reply.related {
            let key = crate::words::key(&related);
            if self.results.related.len() < 10 && !self.results.related.iter().any(|r| crate::words::key(r) == key) {
                self.results.related.push(related);
            }
        }
        for group in reply.groups {
            let items = group.items.into_iter().filter(|i| good(&i.url)).map(|i| Found { sources: vec![id.clone()], shown: vanta_core::address::show(&i.url), ..i });
            let items: Vec<Found> = items.filter(|i| !self.you.rules.hides(&crate::index::site_and_path(&i.url).0)).take(40).collect();
            match self.results.groups.iter_mut().find(|g| g.kind == group.kind) {
                Some(old) => {
                    let known: HashSet<String> = old.items.iter().map(|i| page_key(&i.url)).collect();
                    old.items.extend(items.into_iter().filter(|i| !known.contains(&page_key(&i.url))));
                }
                // Below everything that is on the screen by now.
                None if !items.is_empty() => self.results.groups.push(Group { kind: group.kind, after: self.shown.len() as u32, items }),
                None => {}
            }
        }
    }

    /// Puts what waited below what is there, in order.
    fn settle(&mut self, engine: &Engine) {
        let size = page_size(self.search.kind);
        let held = std::mem::take(&mut self.held);
        self.held = self.place(held, size);
        if self.settled && self.shown.len() < size + LATE {
            // The page was full before a source came. What it has is added below when it is as good as what is there.
            let least = self.shown.iter().map(|i| i.score).fold(f64::INFINITY, f64::min);
            let (late, held) = std::mem::take(&mut self.held).into_iter().partition(|i| i.score >= least && i.sources.iter().any(|s| s.1.is_some()));
            self.held = held;
            let rest = self.place(late, size + LATE);
            self.held.extend(rest);
        }
        self.settled = true;
        self.write();
        let page = self.search.page.max(1);
        let keys = self.shown.iter().map(|i| i.key.clone()).collect();
        let same = Search { page: 0, ..self.results.search.clone() };
        let mut pages = lock(&engine.pages);
        if pages.search.as_ref() != Some(&same) {
            *pages = Pages { search: Some(same), shown: vec![] };
        }
        pages.shown.retain(|(p, _)| *p != page);
        pages.shown.push((page, keys));
    }

    /// Adds items to the screen until there are `most`, and returns the others.
    fn place(&mut self, items: Vec<Item>, most: usize) -> Vec<Item> {
        let above: Vec<String> = self.shown.iter().map(|i| i.entry.host.clone()).collect();
        // Who names a site wants that one, as often as it fits.
        let one_site = !self.query.sites.is_empty() || matches!(self.search.kind, SearchKind::Images | SearchKind::Maps) || self.search.filters.contains_key("outlet");
        let mut ordered = rank::order(items, &above, one_site);
        if self.search.filters.get("order").is_some_and(|o| o == "date") {
            ordered.sort_by(|a, b| b.entry.date.unwrap_or(0.0).total_cmp(&a.entry.date.unwrap_or(0.0)));
        }
        let fits = most.saturating_sub(self.shown.len()).min(ordered.len());
        let rest = ordered.split_off(fits);
        self.shown.extend(ordered);
        rest
    }

    /// Brings `results` up to date.
    fn write(&mut self) {
        // What is there keeps its words; only who found it may have grown.
        for (old, item) in self.results.items.iter_mut().zip(&self.shown) {
            old.sources = item.sources.iter().map(|s| s.0.clone()).collect();
            old.date = item.entry.date;
        }
        let new = self.shown.iter().skip(self.results.items.len()).map(|i| show::found(i, &self.sought));
        let new: Vec<Found> = new.collect();
        self.results.items.extend(new);
        self.results.more |= !self.held.is_empty();
        for (kind, count) in [("hidden", self.hidden), ("lens", self.lens_left_out), ("undated", self.undated), ("unsafe", self.unsafe_)] {
            self.results.notes.retain(|n| n.kind != kind);
            if count > 0 {
                self.results.notes.push(Note { kind: kind.into(), what: String::new(), count });
            }
        }
    }

    /// Whoever hasn't answered by now has given up.
    fn give_up(&mut self, ms: u32) {
        let late = sources::says("It took too long to answer.", self.you.arabic);
        for heard in self.results.sources.iter_mut().filter(|h| h.ms.is_none()) {
            heard.ms = Some(ms);
            heard.trouble = Some(late.clone());
        }
        for card in self.results.cards.iter_mut().filter(|c| c.data.is_null() && c.gap.is_none()) {
            card.gap = Some(late.clone());
        }
    }

    fn end(&mut self) {
        self.results.done = true;
        // Of a source's page too little is known to say that a word is missing.
        let good = self.shown.iter().filter(|i| i.has_all || i.sources.iter().any(|s| s.0 != OWN)).count();
        if self.first_page() && good < 3 && good < self.shown.len() {
            self.results.notes.push(Note { kind: "few".into(), what: String::new(), count: good as u32 });
        }
    }

    fn why(&self, url: &str) -> Vec<Reason> {
        let key = page_key(url);
        let Some(item) = self.shown.iter().chain(&self.held).find(|i| i.key == key) else { return vec![] };
        let arabic = self.you.arabic;
        let all: f64 = item.parts.iter().map(|p| p.1.abs()).sum();
        let mut reasons: Vec<Reason> = vec![];
        for &(factor, value) in &item.parts {
            let share = value / all;
            let text = match factor {
                Factor::Words if item.covers < 0.7 => factor.says(false, arabic).to_string(),
                _ => factor.says(value > 0.0, arabic).to_string(),
            };
            let (text, by) = match factor {
                Factor::You => (text, Some("you".to_string())),
                Factor::Lens => {
                    let name = self.you.rules.lens.as_ref().map(|l| l.name.as_str()).unwrap_or_default();
                    let (line, rule) = item.ruled.as_ref().map(|r| (r.line, r.rule.as_str())).unwrap_or_default();
                    let whose = if arabic { format!("«{name}»، السطر {line}") } else { format!("“{name}”, line {line}") };
                    (format!("{text} ({whose}): {rule}"), self.search.lens.clone().or(Some("lens".into())))
                }
                _ => (text, None),
            };
            // A hundredth of the score is no reason.
            if !text.is_empty() && (share.abs() > 0.03 || by.is_some()) {
                reasons.push(Reason { text, share, by });
            }
        }
        reasons.sort_by(|a, b| b.share.abs().total_cmp(&a.share.abs()));
        // Five are read, ten aren't. What the person did themselves is always among them.
        let mut left = 5;
        reasons.retain(|r| r.by.is_some() || { left -= 1; left >= 0 });
        reasons
    }

    fn with_lens(&self, lens: &Lens) -> Vec<Move> {
        // The places on the screen stand for what the results are worth, so only the lens moves anything here.
        let mut scores: Vec<f64> = self.shown.iter().map(|i| i.score).collect();
        scores.sort_by(|a, b| b.total_cmp(a));
        let mut moves: Vec<(f64, Move)> = vec![];
        for (n, (item, score)) in self.shown.iter().zip(scores).enumerate() {
            let old = item.ruled.as_ref().map_or(0.0, |r| f64::from(r.strength));
            let ruled = lens.judge(&item.entry.url, &item.entry.title, &item.text);
            let (strength, out) = ruled.as_ref().map_or((0.0, false), |r| (f64::from(r.strength), r.discard));
            let score = if out { f64::NEG_INFINITY } else { score + (strength - old) * Factor::Lens.weight() };
            let rule = ruled.map(|r| r.rule).filter(|r| !r.is_empty());
            moves.push((score, Move { url: item.entry.url.clone(), from: n as u32 + 1, to: (!out).then_some(0), rule }));
        }
        moves.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (n, (_, step)) in moves.iter_mut().enumerate() {
            step.to = step.to.map(|_| n as u32 + 1);
        }
        moves.into_iter().map(|m| m.1).collect()
    }
}

/// Judges results by their texts. Cutting texts into words is most of the work of a search, so several threads share it.
fn read(items: &mut [Item], mut texts: Vec<String>, scene: &Scene) {
    let judge = |items: &mut [Item], texts: &mut [String]| {
        for (item, text) in items.iter_mut().zip(texts) {
            item.read(std::mem::take(text));
            item.judge(scene, true);
        }
    };
    let threads = thread::available_parallelism().map_or(1, |n| n.get()).min(4);
    let each = items.len().div_ceil(threads).max(6);
    thread::scope(|scope| {
        let mut parts = items.chunks_mut(each).zip(texts.chunks_mut(each));
        let own = parts.next();
        for (items, texts) in parts {
            // Without a thread left the results stay as they were judged at first.
            _ = thread::Builder::new().spawn_scoped(scope, move || judge(items, texts));
        }
        if let Some((items, texts)) = own {
            judge(items, texts);
        }
    });
}

/// An address a result may lead to.
fn good(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://")) && url.len() <= 2000 && !vanta_core::address::show(url).host.is_empty()
}

/// The filters that only one kind has, as far as the result itself tells. What can't be told stays in.
fn filtered(item: &Item, search: &Search) -> bool {
    let entry = &item.entry;
    search.filters.iter().all(|(name, value)| match (name.as_str(), value.as_str()) {
        ("length", span) => entry.length.is_some_and(|s| match span {
            "short" => s < 240,
            "medium" => (240..=1200).contains(&s),
            "long" => s > 1200,
            _ => true,
        }),
        ("outlet", outlet) => crate::words::fold(&entry.host).contains(&crate::words::fold(outlet)) || crate::words::fold(&entry.site).contains(&crate::words::fold(outlet)),
        ("size", size) => entry.picture.as_ref().filter(|p| p.width > 0).is_none_or(|p| match (size, p.width.max(p.height)) {
            ("small", n) => n < 200,
            ("medium", n) => (200..500).contains(&n),
            ("large", n) => n >= 500,
            _ => true,
        }),
        ("shape", shape) => entry.picture.as_ref().filter(|p| p.width > 0 && p.height > 0).is_none_or(|p| {
            let wide = f64::from(p.width) / f64::from(p.height);
            match shape {
                "square" => (0.9..=1.1).contains(&wide),
                "wide" => wide > 1.1,
                "tall" => wide < 0.9,
                _ => true,
            }
        }),
        ("licence", use_) => entry.picture.as_ref().is_none_or(|p| allows(&p.licence, use_)),
        _ => true,
    })
}

/// May a picture with this licence be used like that? Only what its name says for sure.
fn allows(licence: &str, use_: &str) -> bool {
    let licence = licence.to_lowercase();
    let public = ["public domain", "cc0", "pdm"].iter().any(|p| licence.contains(p));
    let free = licence.contains("cc") || licence.contains("fal") || licence.contains("gfdl");
    let (no_business, no_change) = (licence.contains("nc"), licence.contains("nd"));
    public || match use_ {
        "share" => free,
        "shareCommercially" => free && !no_business,
        "modify" => free && !no_change,
        "modifyCommercially" => free && !no_business && !no_change,
        _ => false,
    }
}

/// `29.37,47.98`
fn coordinates(text: &str) -> Option<(f64, f64)> {
    let (latitude, longitude) = text.split_once(',')?;
    let (latitude, longitude): (f64, f64) = (latitude.trim().parse().ok()?, longitude.trim().parse().ok()?);
    (latitude.abs() <= 90.0 && longitude.abs() <= 180.0).then_some((latitude, longitude))
}

/// Where the town that is meant lies, from the places of the index.
fn origin_of(reader: &Reader, query: &Query, search: &Search) -> Option<(f64, f64)> {
    if !query.wants(Want::Near) && query.place.is_none() && search.kind != SearchKind::Maps {
        return None;
    }
    let town = query.town(search)?;
    if let Some(point) = coordinates(town) {
        return Some(point);
    }
    let place = crate::places::find(town);
    let names: Vec<String> = [town].into_iter().chain(place.iter().flat_map(|p| [p.name, p.arabic])).map(crate::words::key).collect();
    names.iter().find_map(|name| {
        let stems: Vec<String> = crate::words::split(name).into_iter().map(|w| w.stem).collect();
        let ids = reader.first(&format!("{{title}} : \"{}\" AND \"=kplace\"", stems.join(" ").replace('"', "")), 30).ok()?;
        ids.into_iter().filter_map(|id| reader.entry(id).ok()?).find_map(|e| {
            let named = [&e.title].into_iter().chain(&e.names).any(|n| names.contains(&crate::words::key(n)));
            e.place.filter(|_| named).map(|p| (p.latitude, p.longitude))
        })
    })
}

#[cfg(test)]
mod tests;

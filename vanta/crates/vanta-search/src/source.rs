//! Somewhere else results come from. A source only says what to fetch and reads what came back; it never sends anything itself,
//! so it can be tested with answers from a file. `run` does the sending, through a `Fetch`.
use crate::understand::Query;
use std::{sync::atomic::AtomicBool, time::Duration};
use vanta_core::api::{
    Id, Millis,
    search::{About, Answer, Card, Found, Group, Note, Question, Search},
};

/// What a source is asked. It may use less of it than there is, and has to say so in its `sees`.
pub struct Ask<'a> {
    pub search: &'a Search,
    /// The same, understood: words without operators, filters, place, and what the person wants.
    pub query: &'a Query,
    /// What the person decided about sites, and their lens, in the language of Goggles. Only for a source whose results nobody
    /// else may put in order.
    pub goggles: &'a [String],
    /// Milliseconds since 1970, from outside so a test can choose it.
    pub now: Millis,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Request {
    /// Always https.
    pub url: String,
    /// Nothing in them may tell who is asking; the agent is a generic one.
    pub headers: Vec<(String, String)>,
    /// Given for a POST.
    pub body: Option<Vec<u8>>,
    /// The longest answer that is read, in bytes. 0 is the usual 2 MB.
    pub most: usize,
    /// 0 is the usual 4 seconds.
    pub wait: Duration,
    /// The rest can do without it: when it fails, an empty answer stands in its place and the other ones still count.
    pub spare: bool,
}

impl Request {
    pub fn get(url: impl Into<String>) -> Request {
        Request { url: url.into(), ..Default::default() }
    }
}

/// What a source had. Ids of the source are filled in by `run`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Reply {
    /// In the source's own order, of the kind that was asked for.
    pub items: Vec<Found>,
    /// Other kinds that belong to a web search: pictures, news. `after` is set by `run`.
    pub groups: Vec<Group>,
    pub answers: Vec<Answer>,
    pub cards: Vec<Card>,
    pub about: Option<About>,
    pub questions: Vec<Question>,
    pub related: Vec<String>,
    /// What the person has to know, like a country the source doesn't have: kind `region`, `what` the source's name.
    pub notes: Vec<Note>,
    /// There is another page.
    pub more: bool,
}

pub trait Source: Send + Sync {
    /// Who it is. Its `filters` say what it can do; with `safe` among them it is also asked when SafeSearch is strict. A source
    /// with `needs` isn't asked.
    fn about(&self) -> vanta_core::api::search::Source;

    /// What to fetch next, after the answers in `had` (one for each request so far, in order). At first `had` is empty; an
    /// empty list then means that this source has nothing to do with the question, and it isn't named in the results. Later
    /// an empty list means that `had` is enough for `read`. At most three rounds and six requests.
    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request>;

    /// Reads the answers. An error is a short sentence for the person, like `It is asked too often right now.`
    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String>;

    /// The kinds of `Card` it will try to give for this question, like `weather`. The page keeps a place for them, so only when
    /// the question clearly asks for one.
    fn cards(&self, _ask: &Ask) -> Vec<&'static str> {
        vec![]
    }

    /// Words people search for that begin like these, for the list under the search field: what to fetch and how to read it.
    fn suggest(&self, _text: &str, _language: Option<&str>) -> Option<Request> {
        None
    }
    fn suggestions(&self, _answer: &[u8]) -> Vec<String> {
        vec![]
    }
}

/// Sends a request and waits. It keeps to the limits in the request, to https, and gives up soon after `stop` is set.
pub trait Fetch: Send + Sync {
    fn fetch(&self, source: &Id, request: &Request, stop: &AtomicBool) -> Result<Vec<u8>, String>;
}

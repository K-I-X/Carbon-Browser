//! VANTA's own index: one SQLite file, written by `Writer`, read by `Reader`.
//!
//! Full-text search is FTS5 over words this crate prepared (`words`), so its tokenizer only splits at spaces. Besides words
//! the index holds tags such as `=lar` (language) or `=hgithub.com` (site), so a filter costs as little as a word.
//! Documents are numbered by standing, best first, so reading the first ones of a very common word gives the best ones.
mod near;
mod read;
mod write;

pub use near::{apart, print};
pub use read::{Entry, Known, Reader};
pub(crate) use write::{bare_title, cut, file_type, language};
pub use write::{Added, Writer};

use rusqlite::types::{Value, ValueRef};
use serde::{Deserialize, Serialize};
use vanta_core::api::{
    Millis,
    search::{Picture, SearchKind, Spot},
};

/// A file of another format is refused, and the builder makes a new one.
pub const FORMAT: i32 = 1;
/// What is kept of one document. More would be a book, and no question needs all of it.
const LONGEST_TEXT: usize = 60_000;
/// `VANT`
const MARK: i32 = 0x5641_4e54;

/// What goes into the index.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    /// Its one lasting address, https where the site has it. Adding the same address again replaces the document.
    pub url: String,
    pub title: String,
    /// Plain text, one paragraph on each line. A line that begins with `# ` is a heading: what stands below it is taken as
    /// its answer when it is a question.
    pub text: String,
    /// Other names of the thing or site this page is the page of, in any language: `KFH`, `بيت التمويل الكويتي`. They weigh as
    /// much as the title, so only real names.
    pub names: Vec<String>,
    /// What it is in a few words, like `bank in Kuwait`. Given only for pages about one thing; then they can become a card.
    pub short: String,
    /// BCP 47. Missing when it isn't known.
    pub language: Option<String>,
    /// ISO 3166, when the page is about or for one country.
    pub region: Option<String>,
    /// When the page says it was written or last changed. Never the time it was fetched.
    pub date: Option<Millis>,
    /// When it was fetched.
    pub seen: Millis,
    /// Pages are `Web`; a picture, a video, a place, news and so on have their own kind. Everything is found on the web page too,
    /// except pictures.
    pub kind: SearchKind,
    /// The id of a `Collection` made with `Writer::collection`.
    pub collection: String,
    /// The licence of this document when it differs from its collection's.
    pub licence: String,
    /// What the site calls itself. The last one given counts for the whole site.
    pub site: String,
    /// This is the front page of the site or thing named in `title` and `names`, by its owner.
    pub official: bool,
    /// How well known and trusted it is next to all others, 0 to 1: page views, links, or the collection's own measure.
    /// 0.3 when nothing is known.
    pub standing: f64,
    /// Not for everyone to see. Missing when nobody judged it; strict SafeSearch leaves those out.
    pub adult: Option<bool>,
    /// Name and value, for the card.
    pub facts: Vec<(String, String)>,
    pub website: String,
    pub place: Option<Spot>,
    pub picture: Option<Picture>,
    /// Of a video, in seconds.
    pub length: Option<u32>,
}

/// Where documents come from and under which terms.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Collection {
    pub id: String,
    pub name: String,
    /// Like `CC BY-SA 4.0`.
    pub licence: String,
    /// The credit its licence asks for, and where it leads.
    pub credit: String,
    pub link: String,
    /// How many documents are from it. Counted by the writer.
    pub documents: u64,
}

/// What an index holds, for the page that says so.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Holds {
    pub documents: u64,
    pub sites: u64,
    /// Language and number of documents, most first.
    pub languages: Vec<(String, u64)>,
    /// When the document that was fetched longest ago and the newest one were fetched.
    pub oldest: Millis,
    pub newest: Millis,
    pub built: Millis,
    pub collections: Vec<Collection>,
}

/// An error in words, for a log or a notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble(pub String);

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Trouble {}
impl From<rusqlite::Error> for Trouble {
    fn from(e: rusqlite::Error) -> Trouble {
        Trouble(format!("VANTA's index can't be read or written: {e}"))
    }
}

fn kind_tag(kind: SearchKind) -> &'static str {
    match kind {
        SearchKind::Web => "=kweb",
        SearchKind::Images => "=kimage",
        SearchKind::Videos => "=kvideo",
        SearchKind::News => "=knews",
        SearchKind::Maps => "=kplace",
        SearchKind::Shopping => "=koffer",
        SearchKind::Discussions => "=ktalk",
    }
}

const KINDS: [SearchKind; 7] = [
    SearchKind::Web,
    SearchKind::Images,
    SearchKind::Videos,
    SearchKind::News,
    SearchKind::Maps,
    SearchKind::Shopping,
    SearchKind::Discussions,
];

/// A text as it stands in the file: smaller when that helps, which makes room for a third more documents.
fn pack(text: &str) -> Value {
    let small = miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 8);
    if small.len() < text.len() { Value::Blob(small) } else { Value::Text(text.into()) }
}

/// The file may have been downloaded: a text that is broken, or would become larger than any the writer takes, is none.
fn unpack(text: ValueRef) -> String {
    match text {
        ValueRef::Text(text) => String::from_utf8_lossy(text).into_owned(),
        ValueRef::Blob(small) => miniz_oxide::inflate::decompress_to_vec_with_limit(small, LONGEST_TEXT).ok().and_then(|t| String::from_utf8(t).ok()).unwrap_or_default(),
        _ => String::new(),
    }
}

/// A number for a text that is the same on every computer and in every version.
pub(crate) fn hash(text: &str) -> i64 {
    // FNV-1a
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3));
    hash as i64
}

/// The site an address is on, without `www.`, and its path with what follows.
pub(crate) fn site_and_path(url: &str) -> (String, String) {
    let key = vanta_core::address::page_key(url);
    match key.find(['/', '?']) {
        Some(at) => (key[..at].to_lowercase(), key[at..].to_string()),
        None => (key.to_lowercase(), String::new()),
    }
}

#[cfg(test)]
pub(crate) mod tests;

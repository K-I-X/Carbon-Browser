//! Area `search`: VANTA Search. The results page is a real page, `vanta://search/?q=…`, in the tab's own web view, so back,
//! scrolling, find, zoom and printing are the engine's. It sends these commands too; no other page can.
use super::{
    Id, Millis,
    address::{Engine, Shown},
    settings::Values,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SearchCmd {
    /// Starts a search and stops the one this view was running. Replies with a `Results` holding whatever is there at once,
    /// normally VANTA's own index; the event `search.results` follows for every source that answers.
    Run { search: Search },
    /// What the search box offers while typing: the same list as the address bar's, from the same place. Replies with
    /// `Suggestions`; `address.suggestions` follows when the sources that are allowed to help have answered.
    Suggest { text: String, kind: SearchKind },
    /// Ends the running search: late answers are dropped.
    Stop,
    /// Every `Source`, and what each one gets to see.
    Sources,
    /// Leaves a site out of all results from now on. Undo is `hide: false`. Replies with the site's weight before, for the undo.
    Hide { domain: String, hide: bool },
    /// Replies with every hidden domain.
    Hidden,
    /// Shows a site's results higher or lower from now on: -2 to 2, 0 is as they come. Hiding is `Hide`. Replies with the
    /// weight before, for the undo.
    Weigh { domain: String, weight: i8 },
    /// Replies with every `Weighed` site.
    Weighed,
    /// Why this result of the last search stands where it does: replies with `Vec<Reason>`, strongest first.
    Why { url: String },
    /// What the person thinks of a result. Kept on this computer; it goes nowhere else unless they switched that on.
    Judge { search: Search, url: String, good: bool, note: String },
    /// Keeps the search in a Space. Replies with its id.
    Save { search: Search, space: Id },
    Unsave { id: Id },
    /// Replies with `Vec<Saved>`.
    Saved,
    /// Opens these results side by side, next to the results page or instead of it.
    Compare { urls: Vec<String>, keep_results: bool },
    /// Bookmarks a result. Undo is `mark: false`.
    Bookmark { url: String, title: String, mark: bool },
    /// Goes to a tab that is open already.
    Show { tab: Id },
    /// Changes one setting of this page, a key that starts with `search.`; anything else is refused.
    Set { key: String, value: serde_json::Value },
    /// Replies with every `Lens`: the person's own, those they follow, and those one can find.
    Lenses,
    /// Reads a lens without keeping it: replies with a `Checked`.
    CheckLens { text: String },
    /// What a lens would do to the results that were found last: replies with `Vec<Move>`, in the new order.
    TryLens { text: String },
    /// Keeps a lens, as a new one without an id. Replies with the `Lens`.
    SaveLens { id: Option<Id>, text: String },
    /// Follows a lens, or stops.
    FollowLens { id: Id, follow: bool },
    /// Fetches someone's lens from an https address and follows it. Replies with the `Lens`.
    FetchLens { url: String },
    /// Only the person's own.
    RemoveLens { id: Id },
    /// `!` shortcuts whose name, title or site has these words: replies with at most 60 `Shortcut`s, the person's own first.
    Shortcuts { text: String },
    /// Keeps one of the person's own, in place of the one called `was`.
    SaveShortcut { shortcut: Shortcut, was: Option<String> },
    RemoveShortcut { name: String },
}

/// Ranking rules with a name. Plain text, one rule in a line (docs/SEARCH.md); read as data, never run.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Lens {
    pub id: Id,
    pub name: String,
    pub about: String,
    pub author: String,
    pub licence: String,
    /// Where it is from. Empty for the person's own.
    pub url: String,
    pub text: String,
    pub rules: u32,
    /// The person wrote it, so they can change it.
    pub own: bool,
    /// It is offered in the list of a search. Their own always are.
    pub followed: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Checked {
    pub name: String,
    pub about: String,
    pub rules: u32,
    /// Line (from 1) and what is wrong there, as a sentence. One is enough to refuse the lens.
    pub faults: Vec<(u32, String)>,
}

/// Where a result would stand with a lens. Counted from 1.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Move {
    pub url: String,
    pub from: u32,
    /// Missing when the lens leaves it out.
    pub to: Option<u32>,
    /// The rule that did it, as it is written.
    pub rule: Option<String>,
}

/// `!w otters` goes straight to another site's own search.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Shortcut {
    /// Without the `!`.
    pub name: String,
    pub title: String,
    pub site: String,
    /// https, with `%s` where the words go.
    pub url: String,
    pub own: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Search {
    /// As typed, with its operators: `"exact words"`, `-without`, `site:`, `filetype:`, `ext:`, `intitle:`,
    /// `inbody:`, `inpage:`, `lang:`, `loc:`, `before:`, `after:`, `+must`, `AND`, `OR`, `NOT`.
    pub text: String,
    pub kind: SearchKind,
    /// Use the words as they are, without the corrected spelling.
    pub as_typed: bool,
    /// BCP 47, like `ar`. Any language when missing.
    pub language: Option<String>,
    /// ISO 3166, like `KW`: what is near comes first. Everywhere when missing.
    pub region: Option<String>,
    pub from: Option<Millis>,
    pub to: Option<Millis>,
    pub safe: Safe,
    /// A town, when the person gave one, or `29.37,47.98`: two places after the point, about a kilometre, when they allowed it.
    /// `near me` means there.
    pub near: Option<String>,
    /// The ranking rules chosen for this search.
    pub lens: Option<Id>,
    /// This once without what the person decided about sites: weights, hidden ones and the lens.
    pub plain: bool,
    /// What only one kind has, by name: `size` `shape` `colour` `type` `licence` (images), `length` (videos), `outlet` (news),
    /// `order`: `date` (news, discussions, videos), `open` (maps), `price` `shop` `stock` (shopping). Unknown ones are ignored.
    pub filters: BTreeMap<String, String>,
    pub page: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SearchKind {
    #[default]
    Web,
    Images,
    Videos,
    News,
    Maps,
    Shopping,
    Discussions,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Weighed {
    pub domain: String,
    pub weight: i8,
}

/// One thing that moved a result, in words a person understands.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Reason {
    pub text: String,
    /// How much of the score it is, from -1 to 1.
    pub share: f64,
    /// The lens whose rule did it, or `you` for a site the person weighed.
    pub by: Option<Id>,
}

/// Strict also drops what can't be judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Safe {
    Strict,
    #[default]
    Moderate,
    Off,
}

/// Event `search.results`, and the reply to `Run`. Each one replaces the last; results already shown keep their place.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Results {
    pub search: Search,
    /// The spelling used instead, or offered when `corrected` is false.
    pub spelling: Option<String>,
    pub corrected: bool,
    /// What answers the question directly, best first. Nothing here is written by an AI.
    pub answers: Vec<Answer>,
    /// Live facts: weather, a currency, a match, a word's meaning.
    pub cards: Vec<Card>,
    /// What the search is about, when it is clearly one thing.
    pub about: Option<About>,
    pub items: Vec<Found>,
    /// Pictures, videos, news or places that belong on the web page too, each where it should stand.
    pub groups: Vec<Group>,
    /// Questions others answer about this, with the answer and where it is from.
    pub questions: Vec<Question>,
    /// Searches close to this one.
    pub related: Vec<String>,
    /// Open tabs, bookmarks and history that match. They come from this computer and never leave it.
    pub personal: Vec<super::address::Suggestion>,
    pub sources: Vec<Heard>,
    /// What the person has to know about how this was searched.
    pub notes: Vec<Note>,
    /// Every source has answered or given up.
    pub done: bool,
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Found {
    pub url: String,
    #[serde(skip_deserializing)]
    pub shown: Shown,
    pub title: Vec<Words>,
    pub snippet: Vec<Words>,
    /// When the page says it was written or changed. Missing when it isn't known.
    pub date: Option<Millis>,
    pub language: Option<String>,
    /// The id of every `Source` that found it, VANTA's own index first.
    pub sources: Vec<Id>,
    pub visited: bool,
    /// A rule of the person's, or of the lens in use, moved it.
    pub moved: bool,
    pub picture: Option<Picture>,
    /// In seconds.
    pub length: Option<u32>,
    pub place: Option<Spot>,
    pub offer: Option<Offer>,
}

/// A direct answer. Every one says where it comes from: worked out here, or the page it was taken from word for word.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Answer {
    /// `sum`, `units`, `time`, `fact`, `definition` or `passage`: how to draw it.
    pub kind: String,
    /// What was asked, as it was understood.
    pub asked: String,
    pub text: Vec<Words>,
    /// The page it is from. Empty when it was worked out on this computer.
    pub url: String,
    #[serde(skip_deserializing)]
    pub shown: Shown,
    pub title: String,
    pub source: Id,
    pub date: Option<Millis>,
}

/// Live facts from a source, with the time they were true.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Card {
    /// `weather`, `sun`, `currency`, `crypto`, `stock`, `definition`, `translation`, `sport`, `event`, `recipe` and so on.
    pub kind: String,
    pub title: String,
    /// What this kind shows. Its shape is described next to the code that makes it, and checked there.
    #[ts(type = "unknown")]
    pub data: serde_json::Value,
    pub source: Id,
    pub url: String,
    pub at: Option<Millis>,
    /// What is missing and why, when something is.
    pub gap: Option<String>,
}

/// A card about a person, place, work or thing.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct About {
    pub title: String,
    /// A few words, like `capital of Kuwait`.
    pub short: String,
    pub text: String,
    pub picture: Option<Picture>,
    /// Name and value, in the order to show them.
    pub facts: Vec<(String, String)>,
    pub website: String,
    pub place: Option<Spot>,
    pub url: String,
    pub source: Id,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Group {
    pub kind: SearchKind,
    /// How many results stand before it.
    pub after: u32,
    pub items: Vec<Found>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Question {
    pub question: String,
    pub answer: Answer,
}

/// A piece of text; `hit` when the search asked for it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Words {
    pub text: String,
    pub hit: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Picture {
    /// A small version, allowed to be shown by its source.
    pub small: String,
    pub full: String,
    pub width: u32,
    pub height: u32,
    pub author: String,
    /// Like `CC BY-SA 4.0`. Empty when the source doesn't say.
    pub licence: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Spot {
    pub latitude: f64,
    pub longitude: f64,
    pub address: String,
    pub kind: String,
    pub phone: String,
    pub hours: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Offer {
    /// As the source gives it, like `4.250`.
    pub price: String,
    /// ISO 4217, like `KWD`.
    pub currency: String,
    pub seller: String,
    /// When the price was seen.
    pub at: Option<Millis>,
}

/// Somewhere results come from.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Source {
    pub id: Id,
    pub name: String,
    pub kinds: Vec<SearchKind>,
    /// VANTA's own index, which answers on this computer. Everything else is labelled external.
    pub own: bool,
    pub on: bool,
    /// What it gets to see, in one sentence.
    pub sees: String,
    /// The credit its terms ask for, and where it leads.
    pub credit: String,
    pub link: String,
    /// Why it can't be used now, like a missing key, as a sentence.
    pub needs: Option<String>,
    /// For VANTA's own index: what is in it and since when.
    pub holds: Option<String>,
    /// The names in `Search::filters` it can answer, and `date`, `language`, `region`. The page shows no others.
    pub filters: Vec<String>,
}

/// A fact about a search that the page puts in words, in its own language.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Note {
    /// `plain` (an operator nobody knows, taken as words), `undated`, `hidden`, `lens` or `unsafe` (results left out),
    /// `filter` (no source that is on can do it), `region` (a source doesn't know this country).
    pub kind: String,
    /// The operator, filter or source that is meant.
    pub what: String,
    pub count: u32,
}

/// How one source did in this search.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Heard {
    pub source: Id,
    /// Missing while it is still being waited for.
    pub ms: Option<u32>,
    pub count: u32,
    pub trouble: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Saved {
    pub id: Id,
    pub space: Id,
    pub search: Search,
    pub at: Millis,
}

/// Put into the results page when it is served, so it is drawn in its first frame.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchBoot {
    pub results: Option<Results>,
    pub sources: Vec<Source>,
    /// Only the settings a page needs to dress itself and to search.
    pub settings: Values,
    /// Settings the person can't change, because whoever manages this computer set them.
    pub fixed: Vec<String>,
    pub space: Id,
    /// Id and name of every Space a search can be kept in. None in a Ghost window.
    pub spaces: Vec<(Id, String)>,
    /// Other search engines the same words can be taken to.
    pub engines: Vec<Engine>,
    /// The lenses that are followed, without their text.
    pub lenses: Vec<Lens>,
}

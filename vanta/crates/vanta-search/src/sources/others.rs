//! Sources that wait for something: a contact address, or somebody who reads their terms.
use super::{CHANGED, Said, about, address, each, found, json, link, names, news::reply, text, when};
use crate::{
    source::{Ask, Reply, Request, Source},
    understand::Want,
};
use vanta_core::api::search::{SearchKind, Source as About};

/// A web or email address, with nothing in it that could end the header it goes into.
fn is_contact(contact: &str) -> bool {
    let whole = (5..=200).contains(&contact.len()) && contact.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'(' | b')' | b'"' | b'\\' | b';'));
    whole && (contact.starts_with("https://") || contact.split_once('@').is_some_and(|(name, host)| !name.is_empty() && host.contains('.')))
}

pub(super) fn needs_contact(contact: &str) -> Option<String> {
    (!is_contact(contact)).then(|| "It only answers programs that name a contact. Add a web or email address of yours in the settings to use it.".into())
}

/// Only for those the person gave their contact for: the client sends no such thing to anybody else.
pub(super) fn with_contact(contact: &str, url: String) -> Request {
    Request { headers: vec![("User-Agent".into(), format!("open-search-client/1.0 ({contact})"))], ..Request::get(url) }
}

pub(super) const TELLS_CONTACT: &str = "It gets your words, the contact address you gave, and this computer's internet address.";

/// Packed food.
pub struct FoodFacts {
    pub contact: String,
}

impl Source for FoodFacts {
    fn about(&self) -> About {
        About {
            needs: needs_contact(&self.contact),
            sees: TELLS_CONTACT.into(),
            ..about("openfoodfacts", "Open Food Facts", &[SearchKind::Shopping], "Data from Open Food Facts, ODbL", "https://world.openfoodfacts.org/")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let words = Said::of(ask).thing();
        if !had.is_empty() || words.is_empty() || ask.search.page > 1 {
            return vec![];
        }
        let fields = "code,product_name,brands,quantity,nutriscore_grade,last_modified_t";
        let url = if (8..=14).contains(&words.len()) && words.bytes().all(|b| b.is_ascii_digit()) {
            address(&format!("https://world.openfoodfacts.org/api/v3/product/{words}.json"), &[("fields", fields)])
        } else {
            address("https://world.openfoodfacts.org/cgi/search.pl", &[("search_terms", &words), ("search_simple", "1"), ("action", "process"), ("json", "1"), ("page_size", "20"), ("fields", fields)])
        };
        vec![with_contact(&self.contact, url)]
    }

    fn read(&self, _: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let one = serde_json::Value::Array(vec![answer["product"].clone()]);
        let items = each(if answer["product"].is_object() { &one } else { &answer["products"] }, |product| {
            let code = product["code"].as_str().filter(|c| (8..=14).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_digit()))?;
            let score = text(&product["nutriscore_grade"], 1);
            let score = if score.len() == 1 && score.bytes().all(|b| b.is_ascii_lowercase()) { format!("Nutri-Score {}", score.to_uppercase()) } else { String::new() };
            let facts: Vec<String> = [text(&product["brands"], 80), text(&product["quantity"], 40), score].into_iter().filter(|f| !f.is_empty()).collect();
            let mut item = found(format!("https://world.openfoodfacts.org/product/{code}"), text(&product["product_name"], 150), facts.join(", "))?;
            item.date = product["last_modified_t"].as_f64().map(|s| s * 1000.0);
            Some(item)
        })?;
        Ok(Reply { items, ..Default::default() })
    }
}

/// Videos on PeerTube. Off until somebody has read the terms.
pub struct Sepia;

impl Source for Sepia {
    fn about(&self) -> About {
        About {
            needs: Some("Its terms have to be read first: framasoft.org/en/cgu".into()),
            filters: names(&["date", "language", "length", "safe"]),
            ..about("sepia", "Sepia Search", &[SearchKind::Videos, SearchKind::Web], "Sepia Search by Framasoft", "https://sepiasearch.org/")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let words = Said::of(ask).thing();
        let wanted = ask.search.kind == SearchKind::Videos || ask.query.wants(Want::Videos);
        if !had.is_empty() || !wanted || words.is_empty() || ask.search.page > 1 {
            return vec![];
        }
        let mut asked = vec![("search", words.as_str()), ("start", "0"), ("count", "20"), ("sort", "-match"), ("nsfw", "false")];
        if let Some(language) = &ask.query.language {
            asked.push(("languageOneOf[]", language));
        }
        vec![Request::get(address("https://sepiasearch.org/api/v1/search/videos", &asked))]
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let items = each(&answer["data"], |video| {
            // Each video is on a server of its own.
            let mut item = found(link(video["url"].as_str()?)?, text(&video["name"], 200), text(&video["description"], 300))?;
            item.length = video["duration"].as_u64().and_then(|s| u32::try_from(s).ok());
            item.date = video["publishedAt"].as_str().and_then(when);
            Some(item)
        })?;
        Ok(reply(ask, SearchKind::Videos, items))
    }
}

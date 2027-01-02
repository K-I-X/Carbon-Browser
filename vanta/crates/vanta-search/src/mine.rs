//! What the person decided about searching: sites, lenses, `!` shortcuts. The program keeps it, `vanta-index serve --page` has it as
//! long as it runs. Every answer is what the page expects (`vanta_core::api::search`).
use crate::{
    rules::{self, Lens as Rule, Rules},
    run::You,
    shortcuts,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use vanta_core::{
    address::{show, show_text},
    api::{
        Id,
        search::{Lens, Search, SearchCmd, Shortcut, Weighed},
    },
    new_id,
};

/// A lens longer than this is refused, whoever wrote it.
pub const LONGEST_LENS: usize = 2_000_000;
/// The oldest opinion goes when there are more.
const MOST_JUDGED: usize = 500;
/// Of sites, lenses and shortcuts each.
const MOST: usize = 2000;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mine {
    pub weights: Vec<Weighed>,
    pub hidden: Vec<String>,
    /// Their own, and those they fetched.
    pub lenses: Vec<Lens>,
    /// Ids of the offered ones they follow.
    pub followed: Vec<Id>,
    pub shortcuts: Vec<Shortcut>,
    pub judged: Vec<Judged>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Judged {
    pub search: Search,
    pub url: String,
    pub good: bool,
    pub note: String,
}

fn ok(value: impl Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

/// A lens that can be used, or what is wrong with its first line that can't be read.
pub fn read_lens(text: &str) -> Result<Rule, String> {
    if text.len() > LONGEST_LENS {
        return Err("A lens can have two million letters at most.".into());
    }
    Rule::read(text).map_err(|faults| faults.first().map(|(line, what)| format!("Line {line}: {what}")).unwrap_or_default())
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

/// The one called `new` is the last one of the list, in place of every other one that `same` finds.
fn replace<T>(list: &mut Vec<T>, same: impl Fn(&T) -> bool, new: Option<T>) -> Result<(), String> {
    list.retain(|one| !same(one));
    if new.is_some() && list.len() >= MOST {
        return Err(format!("{MOST} is the most there can be. Remove one first."));
    }
    list.extend(new);
    Ok(())
}

impl Mine {
    pub fn all_lenses(&self) -> Vec<Lens> {
        let offered = rules::OFFERED.iter().filter_map(|(id, text)| Some(Lens { id: id.to_string(), followed: self.followed.iter().any(|f| f == id), ..lens(text).ok()? }));
        self.lenses.iter().cloned().chain(offered).collect()
    }

    /// The lenses a search offers, without their text.
    pub fn offered(&self) -> Vec<Lens> {
        self.all_lenses().into_iter().filter(|l| l.followed).map(|l| Lens { text: String::new(), ..l }).collect()
    }

    /// The `!` shortcuts of their own, as `shortcuts::take` wants them.
    pub fn own_shortcuts(&self) -> Vec<shortcuts::Shortcut> {
        self.shortcuts.iter().cloned().map(|Shortcut { name, title, site, url, .. }| shortcuts::Shortcut { name, also: vec![], title, site, url }).collect()
    }

    /// For one search. `off` are the sources that are switched off.
    pub fn you(&self, search: &Search, off: Vec<Id>, arabic: bool) -> You {
        let text = search.lens.as_ref().and_then(|id| {
            let own = self.lenses.iter().find(|l| l.id == *id).map(|l| l.text.as_str());
            own.or_else(|| rules::OFFERED.iter().find(|(o, _)| o == id).map(|(_, text)| *text))
        });
        You { rules: Rules::new(&self.weights, &self.hidden, text.and_then(|t| Rule::read(t).ok())), off, arabic }
    }

    /// Somebody's lens, just fetched from `url`. The same address again brings the newer text.
    pub fn keep_fetched(&mut self, url: &str, text: &str) -> Result<Lens, String> {
        let id = self.lenses.iter().find(|l| !l.own && l.url == url).map_or_else(new_id, |l| l.id.clone());
        let new = Lens { id: id.clone(), url: url.into(), followed: true, ..lens(text)? };
        replace(&mut self.lenses, |l| l.id == id, Some(new.clone()))?;
        Ok(new)
    }

    /// Does what the page asks for. `None` when that has nothing to do with what the person decided.
    pub fn change(&mut self, command: SearchCmd) -> Option<Result<Value, String>> {
        let clean = |domain: String| domain.trim().trim_start_matches("www.").to_lowercase();
        let weight = |weights: &[Weighed], domain: &str| weights.iter().find(|w| w.domain == domain).map_or(0, |w| w.weight);
        Some(match command {
            SearchCmd::Hide { domain, .. } | SearchCmd::Weigh { domain, .. } if clean(domain.clone()).is_empty() || domain.len() > 300 => Err("That isn't a site.".into()),
            SearchCmd::Hide { domain, hide } => {
                let domain = clean(domain);
                let before = weight(&self.weights, &domain);
                replace(&mut self.hidden, |h| *h == domain, hide.then(|| domain.clone())).and_then(|()| ok(before))
            }
            SearchCmd::Hidden => ok(&self.hidden),
            SearchCmd::Weigh { domain, weight: new } => {
                let domain = clean(domain);
                let before = weight(&self.weights, &domain);
                let new = (new != 0).then(|| Weighed { domain: domain.clone(), weight: new.clamp(-2, 2) });
                replace(&mut self.weights, |w| w.domain == domain, new).and_then(|()| ok(before))
            }
            SearchCmd::Weighed => ok(&self.weights),
            SearchCmd::Judge { search, url, good, note } => {
                let note = note.chars().take(1000).collect();
                self.judged.retain(|j| (&j.search.text, &j.url) != (&search.text, &url));
                self.judged.push(Judged { search, url, good, note });
                let over = self.judged.len().saturating_sub(MOST_JUDGED);
                self.judged.drain(..over);
                ok(())
            }
            SearchCmd::CheckLens { text } => ok(rules::check(&text)),
            SearchCmd::Lenses => ok(self.all_lenses()),
            SearchCmd::SaveLens { id, text } => lens(&text).and_then(|read| {
                // One that was just removed comes back under its id.
                let id = id.filter(|id| !rules::OFFERED.iter().any(|(o, _)| o == id)).unwrap_or_else(new_id);
                let new = Lens { id: id.clone(), own: true, followed: true, ..read };
                replace(&mut self.lenses, |l| l.id == id, Some(new.clone()))?;
                ok(new)
            }),
            SearchCmd::FollowLens { id, follow } => match self.lenses.iter_mut().find(|l| l.id == id) {
                Some(lens) => {
                    lens.followed = follow;
                    ok(())
                }
                None if !rules::OFFERED.iter().any(|(o, _)| *o == id) => Err("That lens is already gone.".into()),
                None => replace(&mut self.followed, |f| *f == id, follow.then(|| id.clone())).and_then(ok),
            },
            SearchCmd::RemoveLens { id } => replace(&mut self.lenses, |l| l.id == id, None).and_then(ok),
            SearchCmd::Shortcuts { text } => {
                let find = text.trim().trim_start_matches('!').to_lowercase();
                let own = self.shortcuts.iter().filter(|s| format!("{} {} {}", s.name, s.title, s.site).to_lowercase().contains(&find)).cloned();
                let all = shortcuts::search(&text, 60).into_iter().map(|s| Shortcut { name: s.name, title: s.title, site: s.site, url: s.url, own: false });
                ok(own.chain(all).take(60).collect::<Vec<_>>())
            }
            SearchCmd::SaveShortcut { shortcut, was } => self.save_shortcut(shortcut, was).and_then(ok),
            SearchCmd::RemoveShortcut { name } => replace(&mut self.shortcuts, |s| s.name == name, None).and_then(ok),
            _ => return None,
        })
    }

    fn save_shortcut(&mut self, mut shortcut: Shortcut, was: Option<String>) -> Result<(), String> {
        let url = &shortcut.url;
        if !url.starts_with("https://") || url.matches("%s").count() != 1 || url.len() > 2000 || show_text(url).is_empty() {
            return Err("The address begins with https:// and has one %s where the words go.".into());
        }
        let name = shortcut.name.trim().trim_start_matches('!').to_string();
        if !shortcuts::is_name(&name) {
            return Err("A shortcut's name is one word of at most 30 letters.".into());
        }
        if shortcut.site.is_empty() {
            shortcut.site = show(url).host;
        }
        shortcut.title = shortcut.title.chars().take(100).collect();
        let same = |s: &Shortcut| s.name.to_lowercase() == name.to_lowercase() || Some(&s.name) == was.as_ref();
        replace(&mut self.shortcuts, same, Some(Shortcut { name: name.clone(), own: true, ..shortcut }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "! name: Docs\nhigher docs.rs";

    #[test]
    fn it_is_the_same_after_it_was_kept() {
        let mut mine = Mine::default();
        let mut go = |cmd: Value| mine.change(serde_json::from_value(cmd).unwrap()).unwrap();
        go(serde_json::json!({"cmd": "hide", "domain": "www.A.example", "hide": true})).unwrap();
        go(serde_json::json!({"cmd": "weigh", "domain": "b.example", "weight": 9})).unwrap();
        go(serde_json::json!({"cmd": "followLens", "id": "vanta-code", "follow": true})).unwrap();
        go(serde_json::json!({"cmd": "judge", "search": {"text": "x"}, "url": "https://a.example/", "good": false, "note": "old"})).unwrap();
        let lens = go(serde_json::json!({"cmd": "saveLens", "id": null, "text": TEXT})).unwrap();
        assert!(go(serde_json::json!({"cmd": "hide", "domain": " ", "hide": true})).is_err());
        assert!(go(serde_json::json!({"cmd": "followLens", "id": "nobody", "follow": true})).is_err());
        assert!(mine.change(SearchCmd::Stop).is_none());
        let kept: Mine = serde_json::from_str(&serde_json::to_string(&mine).unwrap()).unwrap();
        assert_eq!(kept, mine);
        assert_eq!((kept.hidden.as_slice(), kept.weights[0].weight), (["a.example".to_string()].as_slice(), 2));
        let search = Search { lens: lens["id"].as_str().map(String::from), ..Default::default() };
        let you = kept.you(&search, vec![], false);
        assert!(you.rules.hides("sub.a.example") && you.rules.lens.is_some());
        assert_eq!(kept.offered().iter().map(|l| (l.name.as_str(), l.text.as_str())).collect::<Vec<_>>().len(), 2);
    }

    #[test]
    fn a_fetched_lens_stays_one_however_often_it_is_fetched() {
        let mut mine = Mine::default();
        let first = mine.keep_fetched("https://a.example/l.goggle", TEXT).unwrap();
        let again = mine.keep_fetched("https://a.example/l.goggle", &format!("{TEXT}\nhigher b.example")).unwrap();
        assert!(first.id == again.id && again.rules == 2 && !again.own && mine.lenses.len() == 1);
        assert!(mine.keep_fetched("https://a.example/l.goggle", "<html>").is_err() && mine.lenses[0].rules == 2);
        assert!(mine.keep_fetched("https://a.example/x", &"x".repeat(LONGEST_LENS + 1)).unwrap_err().contains("million"));
        // Written over by hand it is their own, and the address brings a second one.
        mine.change(SearchCmd::FollowLens { id: first.id, follow: false }).unwrap().unwrap();
        assert!(!mine.lenses[0].followed && mine.offered().is_empty());
    }
}

//! What the person decided about searching, in named parts. What is in them is `vanta_search::mine`'s business.
use super::{Db, Error, Text, readable};
use std::collections::{BTreeMap, HashSet};

pub fn load(db: &mut Db) -> Result<BTreeMap<String, String>, Error> {
    let mut query = db.prepare("SELECT name, value FROM search")?;
    Ok(readable(query.query_map([], |r| Ok((r.get(0)?, r.get::<_, Text>(1)?.0)))?)?.into_iter().collect())
}

/// `None` removes a part.
pub fn save(db: &mut Db, parts: &[(String, Option<String>)]) -> Result<(), Error> {
    let change = db.transaction()?;
    for (name, value) in parts {
        match value {
            Some(value) => change.execute("INSERT OR REPLACE INTO search VALUES (?, ?)", (name, value))?,
            None => change.execute("DELETE FROM search WHERE name = ?", [name])?,
        };
    }
    change.commit()?;
    Ok(())
}

/// Which of these addresses the person has been to.
pub fn visited(db: &mut Db, urls: &[String]) -> Result<HashSet<String>, Error> {
    let mut query = db.prepare_cached("SELECT 1 FROM pages WHERE url = ? AND visits > 0")?;
    urls.iter().filter_map(|url| query.exists([url]).map(|been| been.then(|| url.clone())).transpose()).map(|url| Ok(url?)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        settings::{Settings, search::ENGINE},
        store::{history, schema, settings},
    };

    #[test]
    fn only_a_new_profile_begins_with_vanta_search() {
        let engine = |before: &str| {
            let mut db = Db::open_in_memory().unwrap();
            schema::STEPS[..2].iter().for_each(|step| db.execute_batch(step).unwrap());
            db.execute_batch(before).unwrap();
            schema::STEPS[2..].iter().for_each(|step| db.execute_batch(step).unwrap());
            Settings::load(settings::load(&mut db).unwrap()).get(&ENGINE)
        };
        let space = "INSERT INTO spaces VALUES ('a', 0, '{}');";
        assert_eq!(engine(""), "vanta");
        assert_eq!(engine(space), "google");
        assert_eq!(engine(&format!("{space} INSERT INTO settings VALUES ('search.engine', '\"brave\"');")), "brave");
    }

    #[test]
    fn parts_come_back_and_places_one_was_at_are_known() {
        let mut db = Db::open_in_memory().unwrap();
        schema::STEPS.iter().for_each(|step| db.execute_batch(step).unwrap());
        save(&mut db, &[("hidden".into(), Some("[\"a.example\"]".into())), ("weights".into(), Some("[]".into()))]).unwrap();
        save(&mut db, &[("weights".into(), None)]).unwrap();
        assert_eq!(load(&mut db).unwrap(), [("hidden".to_string(), "[\"a.example\"]".to_string())].into());
        history::record(&mut db, "https://a.example/x", "", false, 1.0).unwrap();
        let asked = ["https://a.example/x", "https://a.example/y"].map(String::from);
        assert_eq!(visited(&mut db, &asked).unwrap(), [asked[0].clone()].into());
    }
}

//! What was downloaded, until the person takes it off the list.
use super::{Db, Error, Kind};
use crate::api::{
    Id,
    downloads::{Download, DownloadState},
};

/// Older ones than this many fall off the list by themselves.
const MOST: u32 = 1000;

/// Keeps a download as it is now.
pub fn save(db: &mut Db, download: &Download) -> Result<(), Error> {
    let data = serde_json::to_string(download).map_err(|e| Error::new(Kind::Other, e.to_string()))?;
    db.execute("INSERT OR REPLACE INTO downloads (id, started, data) VALUES (?, ?, ?)", (&download.id, download.started, data))?;
    db.execute("DELETE FROM downloads WHERE id NOT IN (SELECT id FROM downloads ORDER BY started DESC LIMIT ?)", [MOST])?;
    Ok(())
}

/// The newest first. One that was still going when VANTA ended has failed: nothing of it goes on in another run.
pub fn all(db: &mut Db) -> Result<Vec<Download>, Error> {
    let mut rows = db.prepare_cached("SELECT data FROM downloads ORDER BY started DESC")?;
    let kept = rows.query_map([], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()?;
    let ended = |mut d: Download| {
        if matches!(d.state, DownloadState::Going | DownloadState::Paused) {
            d.state = DownloadState::Failed;
            d.problem = Some("VANTA was closed before it was done.".into());
        }
        (d.speed, d.can_resume) = (0.0, false);
        d
    };
    Ok(kept.iter().filter_map(|data| serde_json::from_str(data).ok()).map(ended).collect())
}

pub fn remove(db: &mut Db, ids: &[Id]) -> Result<(), Error> {
    let change = db.transaction()?;
    for id in ids {
        change.prepare_cached("DELETE FROM downloads WHERE id = ?")?.execute([id])?;
    }
    Ok(change.commit()?)
}

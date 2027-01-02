//! For tests: a small index made of given documents, and a local site that answers in place of everything outside.
use crate::{app::app, exec};
use anyhow::{Result, anyhow};
use serde_json::Value;
use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
    path::PathBuf,
    sync::atomic::AtomicBool,
    time::Duration,
};
use vanta_core::{address::encode, api::Id};
use vanta_search::{
    index::{Collection, Document, Writer},
    source::{Fetch, Request},
};

/// `index`: where the file is or will be. `documents`: what goes into a new one; without them it stays as it is. `site`: who answers,
/// like `127.0.0.1:8080`; without it the real sources do.
pub async fn stand_in(request: &Value) -> Result<Value> {
    let text = |key: &str| request[key].as_str().unwrap_or_default().to_string();
    let index = PathBuf::from(text("index"));
    let documents: Vec<Document> = serde_json::from_value(request["documents"].clone()).unwrap_or_default();
    // Whatever had the old file open lets it go.
    app().search.stand_in(PathBuf::new(), String::new());
    if !documents.is_empty() {
        let file = index.clone();
        exec::thread(move || make(&file, &documents)).await??;
    }
    app().search.stand_in(index, text("site"));
    Ok(Value::Null)
}

fn make(file: &PathBuf, documents: &[Document]) -> Result<()> {
    _ = fs::remove_file(file);
    let wrong = |trouble: vanta_search::index::Trouble| anyhow!(trouble.0);
    let mut writer = Writer::open(file).map_err(wrong)?;
    writer.collection(&Collection { id: "test".into(), name: "Test".into(), ..Collection::default() }).map_err(wrong)?;
    for document in documents {
        writer.add(&Document { collection: "test".into(), ..document.clone() }).map_err(wrong)?;
    }
    writer.finish(crate::app::now()).map_err(wrong)
}

/// Asks the local site for what a source wanted from the web: `/source/wikipedia?url=…`.
pub struct StandIn(pub String);

impl Fetch for StandIn {
    fn fetch(&self, source: &Id, request: &Request, _: &AtomicBool) -> Result<Vec<u8>, String> {
        let ask = || -> std::io::Result<Vec<u8>> {
            let mut line = TcpStream::connect(&self.0)?;
            line.set_read_timeout(Some(Duration::from_secs(10)))?;
            write!(line, "GET /source/{source}?url={} HTTP/1.0\r\nHost: {}\r\n\r\n", encode(&request.url), self.0)?;
            let mut answer = vec![];
            line.read_to_end(&mut answer)?;
            Ok(answer)
        };
        let answer = ask().map_err(|e| e.to_string())?;
        let body = answer.windows(4).position(|w| w == b"\r\n\r\n").map_or(answer.len(), |at| at + 4);
        if answer.get(9..12) != Some(b"200") {
            return Err("It has nothing at this address any more.".into());
        }
        Ok(answer[body..].to_vec())
    }
}

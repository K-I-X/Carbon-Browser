//! Fetches a list: no cookies, no referrer, a name that says nothing. The system's own certificates and proxy count.
use crate::shelf::{Get, Got};
use std::{io::Read, time::Duration};
use ureq::{
    Agent, Proxy,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

pub fn client() -> impl Fn(&Get) -> Result<Got, String> {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    let agent: Agent = Agent::config_builder()
        .tls_config(tls)
        // From the environment, on Windows also from the system's settings.
        .proxy(Proxy::try_from_env())
        .https_only(true)
        .max_redirects(3)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(120)))
        .timeout_connect(Some(Duration::from_secs(15)))
        .user_agent("filter-list-client/1.0")
        .build()
        .into();
    move |get| {
        let mut ask = agent.get(get.url);
        if let Some(etag) = get.etag {
            ask = ask.header("if-none-match", etag);
        } else if let Some(modified) = get.modified {
            ask = ask.header("if-modified-since", modified);
        }
        let mut answer = ask.call().map_err(|e| e.to_string())?;
        if answer.status() == 304 {
            return Ok(Got::Same);
        }
        if answer.status() != 200 {
            return Err(format!("the answer was {}", answer.status()));
        }
        let header = |name: &str| answer.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string);
        let (etag, modified) = (header("etag"), header("last-modified"));
        let mut body = vec![];
        answer.body_mut().as_reader().take(get.most as u64 + 1).read_to_end(&mut body).map_err(|e| e.to_string())?;
        if body.len() > get.most {
            return Err("it is too long".into());
        }
        Ok(Got::New { body, etag, modified })
    }
}

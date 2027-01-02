//! The little of HTTP/1.1 that serving takes: one request on each connection, with limits on everything that comes in.
use std::{
    io::{self, Read, Write},
    net::{IpAddr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const LONGEST_HEAD: usize = 16 * 1024;
pub const LONGEST_BODY: usize = 2 * 1024 * 1024;
/// A request that isn't there by then is somebody holding the line.
const PATIENCE: Duration = Duration::from_secs(10);

#[derive(Debug, Default, PartialEq)]
pub struct Asked {
    pub method: String,
    pub path: String,
    /// Behind the `?`, as it came.
    pub query: String,
    /// Names in small letters.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Asked {
    /// `None` also when it was sent twice: then nobody can tell which one counts.
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut found = self.headers.iter().filter(|h| h.0 == name);
        found.next().filter(|_| found.next().is_none()).map(|h| h.1.as_str())
    }
}

/// Reads one request. The error is the status to answer with.
pub fn read(from: &mut impl Read, longest_body: usize) -> Result<Asked, u16> {
    let started = Instant::now();
    let mut had = vec![];
    let mut part = [0; 4096];
    let mut more = |had: &mut Vec<u8>| -> Result<(), u16> {
        let n = from.read(&mut part).map_err(|_| 408_u16)?;
        if n == 0 || started.elapsed() > PATIENCE {
            return Err(if n == 0 { 400 } else { 408 });
        }
        had.extend_from_slice(&part[..n]);
        Ok(())
    };
    let end = loop {
        if let Some(at) = had.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        if had.len() > LONGEST_HEAD {
            return Err(431);
        }
        more(&mut had)?;
    };
    let head = std::str::from_utf8(&had[..end]).map_err(|_| 400_u16)?;
    let mut lines = head.split("\r\n");
    let first: Vec<&str> = lines.next().unwrap_or_default().split(' ').collect();
    let [method, target, "HTTP/1.1" | "HTTP/1.0"] = first[..] else { return Err(400) };
    if !target.starts_with('/') {
        return Err(400);
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let header = |line: &str| line.split_once(':').map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_string()));
    let headers: Vec<(String, String)> = lines.map(header).collect::<Option<_>>().ok_or(400_u16)?;
    let mut asked = Asked { method: method.into(), path: path.into(), query: query.into(), headers, body: vec![] };
    if asked.headers.iter().any(|h| h.0 == "transfer-encoding") {
        return Err(411);
    }
    let length = match asked.headers.iter().filter(|h| h.0 == "content-length").count() {
        0 => 0,
        1 => asked.header("content-length").and_then(|l| l.parse().ok()).ok_or(400_u16)?,
        _ => return Err(400),
    };
    if length > longest_body {
        return Err(413);
    }
    asked.body = had.split_off(end + 4);
    while asked.body.len() < length {
        more(&mut asked.body)?;
    }
    asked.body.truncate(length);
    Ok(asked)
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        206 => "Partial Content",
        302 => "Found",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        411 => "Length Required",
        413 => "Content Too Large",
        416 => "Range Not Satisfiable",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Error",
    }
}

/// Writes the head of an answer. Without a length it lasts until the line is closed.
pub fn head(to: &mut impl Write, status: u16, headers: &[(&str, String)], length: Option<u64>) -> io::Result<()> {
    let mut out = format!("HTTP/1.1 {status} {}\r\nConnection: close\r\n", reason(status));
    for (name, value) in headers {
        // No line of a header can be made from outside.
        out += &format!("{name}: {}\r\n", value.replace(['\r', '\n'], " "));
    }
    if let Some(length) = length {
        out += &format!("Content-Length: {length}\r\n");
    }
    to.write_all((out + "\r\n").as_bytes())
}

pub fn answer(to: &mut impl Write, status: u16, headers: &[(&str, String)], body: &[u8]) -> io::Result<()> {
    head(to, status, headers, Some(body.len() as u64))?;
    to.write_all(body)?;
    to.flush()
}

/// Gives every connection to `handle`, each on a thread of its own and at most `most` at once. Never returns.
pub fn listen(on: TcpListener, most: usize, handle: impl Fn(Asked, IpAddr, &mut TcpStream) + Send + Sync + 'static) {
    let (handle, open) = (Arc::new(handle), Arc::new(AtomicUsize::new(0)));
    for stream in on.incoming() {
        let Ok(mut stream) = stream else {
            // Out of handles, most likely: some will be free again in a moment.
            thread::sleep(Duration::from_millis(50));
            continue;
        };
        _ = stream.set_read_timeout(Some(PATIENCE));
        _ = stream.set_write_timeout(Some(PATIENCE));
        _ = stream.set_nodelay(true);
        if open.load(Ordering::Relaxed) >= most {
            _ = answer(&mut stream, 503, &[], b"");
            continue;
        }
        open.fetch_add(1, Ordering::Relaxed);
        let (handle, count) = (handle.clone(), open.clone());
        let work = move || {
            // Counted down also when `handle` panics.
            struct Done(Arc<AtomicUsize>);
            impl Drop for Done {
                fn drop(&mut self) {
                    self.0.fetch_sub(1, Ordering::Relaxed);
                }
            }
            let _done = Done(count);
            let Ok(from) = stream.peer_addr() else { return };
            match read(&mut stream, LONGEST_BODY) {
                Ok(asked) => handle(asked, from.ip(), &mut stream),
                Err(status) => _ = answer(&mut stream, status, &[], b""),
            }
        };
        if thread::Builder::new().name("serve".into()).spawn(work).is_err() {
            open.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(text: &str) -> Result<Asked, u16> {
        read(&mut text.as_bytes(), 10)
    }

    #[test]
    fn a_request_is_read_with_its_limits() {
        let asked = ask("POST /call?view=1 HTTP/1.1\r\nHost: localhost\r\nContent-Length: 3\r\n\r\nabcdef").unwrap();
        assert_eq!((asked.method.as_str(), asked.path.as_str(), asked.query.as_str(), asked.body.as_slice()), ("POST", "/call", "view=1", &b"abc"[..]));
        assert_eq!((asked.header("host"), asked.header("nothing")), (Some("localhost"), None));
        for (text, status) in [
            ("", 400),
            ("GET / HTTP/1.1\r\n", 400),
            ("GET /\r\n\r\n", 400),
            ("GET http://a.org/ HTTP/1.1\r\n\r\n", 400),
            ("GET / HTTP/1.1\r\nno colon\r\n\r\n", 400),
            ("GET / HTTP/1.1\r\nContent-Length: 11\r\n\r\n", 413),
            ("GET / HTTP/1.1\r\nContent-Length: -1\r\n\r\n", 400),
            ("GET / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab", 400),
            ("GET / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n", 411),
            ("GET / HTTP/1.1\r\nContent-Length: 9\r\n\r\nab", 400),
        ] {
            assert_eq!(ask(text), Err(status), "{text}");
        }
        assert_eq!(read(&mut &*vec![b'a'; 100_000], 10), Err(431));
        assert_eq!(read(&mut &b"GET /\xff HTTP/1.1\r\n\r\n"[..], 10), Err(400));
        assert_eq!(ask("GET / HTTP/1.1\r\nHost: a\r\nHost: b\r\n\r\n").unwrap().header("host"), None);
    }

    #[test]
    fn a_header_stays_one_line() {
        let mut out = vec![];
        answer(&mut out, 302, &[("Location", "https://a.org/\r\nSet-Cookie: x".into())], b"").unwrap();
        assert_eq!(String::from_utf8(out).unwrap().lines().filter(|l| l.starts_with("Set-Cookie")).count(), 0);
    }
}

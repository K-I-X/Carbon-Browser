//! The numbers of docs/BLOCKING.md, with the real lists, on the computer it runs on (Linux, for the memory).
//!   cargo run --release -p vanta-block --features net --example measure -- <folder> [annoyances]
//! The first run in a folder fetches the lists that are due, only from GitHub's raw files. Run it again to see the ready file opened.
use std::{fs, hint::black_box, path::PathBuf, sync::Arc, time::Instant};
use vanta_block::*;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let folder = PathBuf::from(args.first().map_or("measure", String::as_str));
    let mut shelf = Shelf::new(&folder);
    shelf.annoyances = args.len() > 1;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs());
    if shelf.due(now) {
        let client = net::client();
        let (asked, begun) = (std::cell::Cell::new(0), Instant::now());
        let changed = shelf.renew(now, &|get: &Get| {
            if !get.url.starts_with("https://raw.githubusercontent.com/") {
                return Err("not from here".into());
            }
            asked.set(asked.get() + 1);
            let got = client(get);
            println!("  {} {}", get.url, match &got { Ok(Got::Same) => "is the same".into(), Ok(Got::New { body, .. }) => format!("{} bytes", body.len()), Err(why) => why.clone() });
            got
        })?;
        println!("renewed: {changed}, {} requests, {:?}", asked.get(), begun.elapsed());
        for list in shelf.standing() {
            println!("  {:<40} {:?}", list.title, list.failed);
        }
    }
    _ = shelf.standing();
    let ready = fs::exists(folder.join("ready.bin"))?;
    let before = memory();
    let begun = Instant::now();
    let rules = shelf.rules();
    println!("{} in {:?}: {:?}", if ready { "opened" } else { "built and written" }, begun.elapsed(), rules.count());
    println!("ready file {} KB, memory {before} before, {} after", fs::metadata(folder.join("ready.bin"))?.len() / 1024, memory());

    let guard = Guard::new(Arc::new(rules), Level::Standard, &[]);
    let lists = [fs::read_to_string(folder.join("easylist.txt"))?, fs::read_to_string(folder.join("easyprivacy.txt"))?];
    let asks = asks(&lists);
    for pass in ["first time", "second time"] {
        let mut stopped = 0;
        let mut times: Vec<_> = asks
            .iter()
            .map(|(url, page, kind)| {
                let begun = Instant::now();
                let answer = black_box(guard.ask(&Ask { url, page, frame: None, kind: *kind, method: "GET" }));
                let took = begun.elapsed();
                stopped += usize::from(answer != Answer::Allow);
                (took, url)
            })
            .collect();
        times.sort();
        let at = |part: f64| times[(times.len() as f64 * part) as usize].0;
        println!("{} requests, {pass}: {stopped} stopped; middle {:?}, 99 of 100 under {:?}, worst {:?}", times.len(), at(0.5), at(0.99), at(0.9999));
    }
    let long = format!("https://api.example.com/v1/x?{}", "state=a1b2c3&".repeat(5000));
    let begun = Instant::now();
    black_box(guard.ask(&Ask { url: &long, page: "https://www.example.com/", frame: None, kind: Kind::Fetch, method: "GET" }));
    println!("an address of {} KB: {:?}", long.len() / 1024, begun.elapsed());
    println!("memory after asking {}", memory());
    // As when lists are renewed while the windows go on with the old rules.
    let mut guard = guard;
    for n in 0..5 {
        shelf.own = format!("||mine{n}.example^");
        guard.renew(Arc::new(shelf.rules()));
    }
    println!("memory after building anew 5 times {}", memory());
    shelf.own.clear();
    shelf.rules(); // leaves the ready file for the next run
    Ok(())
}

/// What pages ask for: three in ten go to a host of the lists, the rest are the pages' own files, pictures with long names and libraries.
fn asks(lists: &[String]) -> Vec<(String, String, Kind)> {
    let hosts: Vec<&str> = lists.iter().flat_map(|l| l.lines()).filter_map(|l| l.strip_prefix("||")?.strip_suffix("^$third-party")).filter(|h| !h.contains(['/', '*', '$'])).collect();
    let kinds = [Kind::Script, Kind::Image, Kind::Fetch, Kind::Image, Kind::Style, Kind::Font, Kind::Frame, Kind::Image, Kind::Script, Kind::Ping];
    (0..10_000usize)
        .map(|n| {
            let odd = n.wrapping_mul(0x9E37_79B9) % 0xFFFF_FFFF;
            let page = format!("https://www.site{}.{}/news/{odd}", n % 97, ["com", "org", "co.uk", "com.kw", "de"][n % 5]);
            let url = match n % 10 {
                0..3 => format!("https://{}/{}?id={odd:x}&cb={n}&ref=https%3A%2F%2Fwww.site.com%2Fnews", hosts[odd % hosts.len()], ["tag.js", "pixel.gif", "collect"][n % 3]),
                3 => format!("https://www.site{}.com/static/js/main.{odd:x}.chunk.js", n % 97),
                4 => format!("https://images{}.cdn-pictures.net/w_640,h_480,c_fill,q_auto/v{odd}/articles/{n}/the-long-name-of-a-picture-{odd:x}.webp", n % 9),
                5 => format!("https://cdn.jsdelivr.net/npm/library-{}@{}.2.1/dist/library.min.js", n % 300, n % 9),
                6 => format!("https://fonts.gstatic.com/s/family{}/v{}/{odd:x}{n:x}.woff2", n % 200, n % 30),
                7 => format!("https://api.site{}.com/v2/graphql?operationName=Query{}&variables=%7B%22id%22%3A{odd}%2C%22first%22%3A20%7D&extensions=%7B%22persistedQuery%22%3A%7B%22sha256Hash%22%3A%22{odd:x}{odd:x}{odd:x}%22%7D%7D", n % 97, n % 50),
                8 => format!("https://i.ytimg.com/vi/{odd:x}/hqdefault.jpg?sqp={odd:x}{n:x}&rs={odd:x}"),
                _ => format!("https://www.site{}.com/_next/static/css/{odd:x}.css?dpl={n}", n % 97),
            };
            (url, page, kinds[n / 10 % kinds.len()])
        })
        .collect()
}

/// What the program itself holds, and the most it ever held, in KB.
fn memory() -> String {
    format!("{} KB (at most {} KB)", status("VmRSS:"), status("VmHWM:"))
}

fn status(what: &str) -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    status.lines().find_map(|l| l.strip_prefix(what)?.trim().strip_suffix(" kB")?.trim().parse().ok()).unwrap_or_default()
}

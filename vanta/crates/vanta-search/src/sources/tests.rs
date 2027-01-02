//! Every source with made-up answers in the shape its documentation gives, then with broken and hostile ones. Nothing here is a
//! real result: names, numbers and addresses are samples.
use super::*;
use crate::{
    source::Reply,
    understand,
};
use serde_json::json;
use vanta_core::api::search::{Safe, Search};

/// 2 January 2027, 10:00 in London and 13:00 in Kuwait.
const NOW: Millis = 1_798_884_000_000.0;

pub(super) fn with<T>(search: Search, goggles: &[String], f: impl FnOnce(&Ask) -> T) -> T {
    let query = understand::read(&search);
    f(&Ask { search: &search, query: &query, goggles, now: NOW })
}

pub(super) fn ask<T>(text: &str, f: impl FnOnce(&Ask) -> T) -> T {
    with(Search { text: text.into(), region: Some("KW".into()), ..Default::default() }, &[], f)
}

fn view(text: &str, kind: SearchKind) -> Search {
    Search { text: text.into(), kind, region: Some("KW".into()), ..Default::default() }
}

/// Everything a source could be given.
fn whole() -> Vec<Arc<dyn Source>> {
    all(&Setup { contact: "sample@example.org".into(), keys: ["brave", "mojeek", "openverse"].map(|id| (id.to_string(), "sample-key-1".to_string())).into(), service: String::new() })
}

fn source(id: &str) -> Arc<dyn Source> {
    whole().into_iter().find(|s| s.about().id == id).unwrap_or_else(|| panic!("no source {id}"))
}

/// The address it asks for, or nothing.
fn first(id: &str, search: Search) -> String {
    with(search, &[], |a| source(id).ask(a, &[]).first().map(|r| r.url.clone()).unwrap_or_default())
}

fn read(id: &str, search: Search, had: &[&Value]) -> Result<Reply, String> {
    let had: Vec<Vec<u8>> = had.iter().map(|h| h.as_str().map_or_else(|| h.to_string().into_bytes(), |t| t.as_bytes().to_vec())).collect();
    with(search, &[], |a| source(id).read(a, &had))
}

fn title(found: &Found) -> &str {
    &found.title[0].text
}

fn says_(found: &Found) -> &str {
    &found.snippet[0].text
}

const RSS: &str = r#"<?xml version="1.0"?><rss version="2.0"><channel><title>Sample</title><link>https://globalvoices.org</link>
<item><title>A sample story about Kuwait &amp; the sea</title><link>https://globalvoices.org/2026/12/30/sample/</link>
<dc:creator><![CDATA[Sample Writer]]></dc:creator><pubDate>Wed, 30 Dec 2026 10:00:00 +0000</pubDate>
<description><![CDATA[<p>People &#8220;talk&#8221; about it.</p><script>alert(1)</script>]]></description><content:encoded><![CDATA[<p>Long</p>]]></content:encoded></item>
<item><title>Elsewhere</title><link>https://evil.example/</link><description>x</description></item></channel></rss>"#;

/// Id, question, and one answer for each round.
fn samples() -> Vec<(&'static str, Search, Vec<Value>)> {
    let web = |t: &str| view(t, SearchKind::Web);
    let file = json!({"query": {"pages": {
        "7": {"index": 2, "title": "File:Second_sample.webm", "imageinfo": [{"descriptionurl": "https://commons.wikimedia.org/wiki/File:Second_sample.webm", "duration": 61.4, "width": 1280, "height": 720,
            "url": "https://upload.wikimedia.org/wikipedia/commons/b/bb/Second_sample.webm", "thumburl": "https://upload.wikimedia.org/wikipedia/commons/thumb/b/bb/Second_sample.webm/330px.jpg",
            "extmetadata": {"LicenseShortName": {"value": "CC0"}, "Artist": {"value": "B"}}}]},
        "9": {"index": 1, "title": "File:Kuwait_Towers_sample.jpg", "imageinfo": [{"descriptionurl": "https://commons.wikimedia.org/wiki/File:Kuwait_Towers_sample.jpg", "width": 4000, "height": 3000,
            "url": "https://upload.wikimedia.org/wikipedia/commons/a/aa/Kuwait_Towers_sample.jpg", "thumburl": "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/aa/Kuwait_Towers_sample.jpg/330px.jpg?utm_source=sample",
            "extmetadata": {"LicenseShortName": {"value": "CC BY-SA 4.0"}, "Artist": {"value": "<a href=\"//x\">Sample Photographer</a>"}, "ImageDescription": {"value": "Three towers"}, "DateTimeOriginal": {"value": "2020-05-01 10:00:00"}}}]},
        "11": {"index": 3, "title": "File:Nude_sample.jpg", "imageinfo": [{"descriptionurl": "https://commons.wikimedia.org/wiki/File:Nude_sample.jpg", "width": 400, "height": 300,
            "url": "https://upload.wikimedia.org/wikipedia/commons/c/cc/Nude_sample.jpg", "thumburl": "https://upload.wikimedia.org/wikipedia/commons/thumb/c/cc/Nude_sample.jpg/330px.jpg",
            "extmetadata": {"LicenseShortName": {"value": "CC0"}}}]}}}, "continue": {"gsroffset": 40}});
    vec![
        (
            "wikipedia",
            web("kuwait"),
            vec![
                json!({"pages": [
                    {"id": 1, "key": "Kuwait", "title": "Kuwait", "excerpt": "<span class=\"searchmatch\">Kuwait</span> is a sample &amp; a country", "description": "Country in West Asia", "matched_title": null, "thumbnail": null},
                    {"id": 2, "key": "Kuwait_City", "title": "Kuwait City", "excerpt": "The capital", "description": null}]}),
                json!({"type": "standard", "title": "Kuwait", "description": "Country", "extract": "Kuwait is a sample country.", "originalimage": {"source": "https://upload.wikimedia.org/wikipedia/commons/a/aa/Kuwait_Towers_sample.jpg?utm_source=sample"}}),
                file.clone(),
            ],
        ),
        (
            "wikidata",
            web("population of kuwait"),
            vec![
                json!({"search": [{"id": "Q817", "label": "Kuwait", "description": "sample country", "match": {"text": "Kuwait"}}], "success": 1}),
                json!({"results": {"bindings": [
                    {"p": {"value": "http://www.wikidata.org/prop/P1082"}, "v": {"value": "4100000"}, "at": {"value": "2017-01-01T00:00:00Z"}},
                    {"p": {"value": "http://www.wikidata.org/prop/P1082"}, "v": {"value": "+4800000"}, "at": {"value": "2023-01-01T00:00:00Z"}}]}}),
            ],
        ),
        (
            "wiktionary",
            web("define serendipity"),
            vec![json!({"en": [{"partOfSpeech": "Noun", "language": "English", "definitions": [{"definition": "A <b>sample</b> of luck.", "parsedExamples": [{"example": "It was <i>serendipity</i>."}]}, {"definition": ""}]}]})],
        ),
        ("commons", view("kuwait towers", SearchKind::Images), vec![file]),
        ("globalvoices", view("kuwait news", SearchKind::News), vec![json!(RSS)]),
        (
            "hackernews",
            view("rust compiler", SearchKind::Discussions),
            vec![json!({"hits": [{"objectID": "123", "title": "A sample about Rust", "url": "https://example.com/", "points": 10, "num_comments": 5, "created_at": "2026-12-30T10:00:00Z", "author": "sample_person"}], "nbPages": 3})],
        ),
        (
            "github",
            web("pdf library"),
            vec![json!({"items": [{"full_name": "sample/pdf", "html_url": "https://github.com/sample/pdf", "description": "Reads PDF", "stargazers_count": 1200, "language": "Rust", "license": {"spdx_id": "MIT"}, "pushed_at": "2026-12-30T10:00:00Z", "owner": {"login": "sample", "email": "sample@example.org"}}]})],
        ),
        (
            "npm",
            web("npm left pad"),
            vec![json!({"objects": [{"downloads": {"weekly": 12}, "package": {"name": "sample-pad", "version": "1.0.0", "description": "Pads", "license": "MIT", "date": "2026-12-30T10:00:00Z",
                "links": {"npm": "https://www.npmjs.com/package/sample-pad"}, "author": {"name": "Sample Person", "email": "sample@example.org"}, "maintainers": [{"email": "sample@example.org"}]}}]})],
        ),
        (
            "weather",
            web("weather kuwait"),
            vec![json!({"timezone": "Asia/Kuwait", "current": {"time": "2027-01-02T13:00", "temperature_2m": 18.2, "apparent_temperature": 17.0, "relative_humidity_2m": 40, "weather_code": 61, "wind_speed_10m": 12.3},
                "hourly": {"time": ["2027-01-02T12:00", "2027-01-02T13:00", "2027-01-02T14:00"], "temperature_2m": [17.5, 18.2, 18.9], "precipitation_probability": [0, 35, null]},
                "daily": {"time": ["2027-01-02"], "weather_code": [61], "temperature_2m_max": [19.5], "temperature_2m_min": [9.1]}})],
        ),
        (
            "frankfurter",
            web("100 kwd to usd"),
            vec![json!([{"date": "2026-12-03", "base": "KWD", "quote": "USD", "rate": 3.0}, {"date": "2027-01-01", "base": "KWD", "quote": "USD", "rate": 3.3}, {"date": "2026-12-20", "base": "KWD", "quote": "USD", "rate": 3.1}])],
        ),
        ("exchange-api", web("bitcoin price"), vec![json!({"date": "2027-01-02", "btc": {"kwd": 30000.5, "usd": 97000}})]),
        ("crates", web("rust crate for json"), vec![json!({"crates": [{"name": "sample-json", "description": "Reads JSON", "max_version": "1.2.3", "recent_downloads": 9, "updated_at": "2026-12-30T10:00:00Z"}]})]),
        ("openfoodfacts", view("sample dates", SearchKind::Shopping), vec![json!({"products": [{"code": "6271234567890", "product_name": "Sample dates", "brands": "Sample", "quantity": "500 g", "nutriscore_grade": "c", "last_modified_t": 1_798_000_000}]})]),
        ("gdelt", view("oil prices", SearchKind::News), vec![json!({"articles": [{"url": "https://example.com/story", "title": "A sample on oil", "seendate": "20270102T091500Z", "domain": "example.com", "language": "English"}]})]),
        ("sepia", view("kuwait", SearchKind::Videos), vec![json!({"total": 1, "data": [{"url": "https://video.example.org/w/abc", "name": "A sample video", "description": "x", "duration": 75, "publishedAt": "2026-12-30T10:00:00.000Z"}]})]),
        ("stackexchange", view("rust borrow error", SearchKind::Discussions), vec![json!({"items": [{"title": "A sample &quot;question&quot;", "link": "https://stackoverflow.com/questions/1/sample", "score": -2, "answer_count": 3, "is_answered": true, "last_activity_date": 1_798_000_000}]})]),
        (
            "brave",
            web("kuwait museums"),
            vec![json!({"query": {"original": "kuwait museums", "more_results_available": true}, "web": {"results": [
                {"title": "", "url": "https://museum.example/", "description": "", "meta_url": {"hostname": "museum.example"}},
                {"title": "Sample &amp; museum", "url": "https://b.example/", "description": "A <strong>sample</strong>", "page_age": "2025-04-01T13:20:42"}]}})],
        ),
        ("mojeek", web("kuwait museums"), vec![json!({"response": {"status": "OK", "results": [{"url": "https://museum.example/", "title": "Sample museum", "desc": "x", "timestamp": 1_798_000_000}]}})]),
        (
            "openverse",
            view("tree bark", SearchKind::Images),
            vec![json!({"page_count": 3, "results": [{"title": "Sample bark", "foreign_landing_url": "https://photos.example/1", "url": "https://cdn.example/1.jpg", "thumbnail": "https://api.openverse.org/v1/images/1/thumb/", "width": 960, "height": 640,
                "creator": "Sample Person", "license": "by-sa", "license_version": "4.0"}]})],
        ),
    ]
}

fn sample(id: &str) -> (Search, Vec<Value>) {
    samples().into_iter().find(|s| s.0 == id).map(|s| (s.1, s.2)).unwrap()
}

fn reply(id: &str) -> Reply {
    let (search, had) = sample(id);
    read(id, search, &had.iter().collect::<Vec<_>>()).unwrap_or_else(|e| panic!("{id}: {e}"))
}

#[test]
fn every_source_has_a_sample_and_asks_over_https_in_as_many_rounds() {
    let ids: Vec<String> = whole().iter().map(|s| s.about().id).collect();
    assert_eq!(ids.len(), samples().len(), "{ids:?}");
    for (id, search, had) in samples() {
        let bytes: Vec<Vec<u8>> = had.iter().map(|h| h.to_string().into_bytes()).collect();
        with(search, &[], |a| {
            for round in 0..had.len() {
                let next = source(id).ask(a, &bytes[..round]);
                assert!(next.len() == 1 && next[0].url.starts_with("https://") && next[0].url.len() < 3000, "{id} {round}: {next:?}");
            }
            assert!(source(id).ask(a, &bytes).is_empty(), "{id} asks for more than it reads");
        });
    }
}

#[test]
fn which_are_on_and_why_the_others_are_not() {
    let on = |setup: &Setup| -> Vec<String> { all(setup).iter().map(|s| s.about()).filter(|a| a.needs.is_none()).map(|a| a.id).collect() };
    let usual = ["wikipedia", "wikidata", "wiktionary", "commons", "globalvoices", "hackernews", "github", "npm", "weather", "frankfurter", "exchange-api"];
    assert_eq!(on(&Setup::default()), usual);
    for bad in ["x", "sample", "a@b", "sample@example.org\r\nX: y", "https://a b", "(a@b.example)"] {
        assert_eq!(on(&Setup { contact: bad.into(), ..Default::default() }).len(), usual.len(), "{bad}");
    }
    assert!(on(&Setup { contact: "https://example.org/me".into(), ..Default::default() }).ends_with(&["crates".into(), "openfoodfacts".into()]));
    // Neither a key nor a service helps where nobody has read the terms.
    let keys = ["brave", "mojeek", "openverse"].map(|id| (id.to_string(), "sample-key-1".to_string()));
    assert!(on(&Setup { keys: keys.into(), ..Default::default() }).ends_with(&["brave".into(), "openverse".into()]));
    assert!(on(&Setup { service: "https://search.example.org".into(), ..Default::default() }).ends_with(&["brave".into(), "openverse".into()]));
    for bad in ["http://search.example.org", "https://localhost", "https://a:b@example.org", "search"] {
        assert_eq!(on(&Setup { service: bad.into(), ..Default::default() }).len(), usual.len(), "{bad}");
    }
    for about in all(&Setup::default()).iter().map(|s| s.about()) {
        for text in [Some(about.sees.clone()), about.needs.clone(), about.holds.clone()].into_iter().flatten() {
            assert!(text.ends_with('.') || text.contains(": "), "{text}");
            assert_ne!(says(&text, true), text, "no Arabic for it");
        }
        assert!(!about.credit.is_empty() && about.link.starts_with("https://"), "{}", about.id);
    }
    assert!(source("wikipedia").about().sees.contains("internet address"));
    assert_eq!(says("It asked to be left alone for 30 seconds.", true), "طلب أن يُترك 30 ثانية.");
    assert_eq!(says("Something new.", true), "Something new.");
}

#[test]
fn who_is_asked_what() {
    let web = |t: &str| view(t, SearchKind::Web);
    for (id, search, wanted) in [
        ("wikipedia", web("طقس الكويت"), ""),
        ("wikipedia", web("5 kg to lb"), ""),
        ("wikipedia", web("100 kwd to usd"), ""),
        ("wikidata", web("100 kwd to usd"), ""),
        ("wikipedia", web("أبراج الكويت"), "https://ar.wikipedia.org/w/rest.php/v1/search/page?q=%D8%A3%D8%A8%D8%B1%D8%A7%D8%AC+%D8%A7%D9%84%D9%83%D9%88%D9%8A%D8%AA&limit=5"),
        ("wikipedia", web("\"kuwait towers\" -hotel"), "https://en.wikipedia.org/w/rest.php/v1/search/page?q=%22kuwait+towers%22+-hotel&limit=5"),
        ("wikipedia", web("towers site:kuna.net.kw"), ""),
        ("wikipedia", web("towers site:wikipedia.org"), "https://en.wikipedia.org/w/rest.php/v1/search/page?q=towers&limit=20"),
        ("wikipedia", web("towers filetype:pdf"), ""),
        ("wikipedia", web("tour lang:fr"), "https://fr.wikipedia.org/w/rest.php/v1/search/page?q=tour&limit=5"),
        ("wikipedia", web("x lang:xx"), ""),
        ("wikidata", web("how to install rust"), ""),
        ("globalvoices", web("kuwait"), ""),
        ("globalvoices", web("أخبار الكويت اليوم"), "https://ar.globalvoices.org/?s=%D8%A7%D9%84%D9%83%D9%88%D9%8A%D8%AA&feed=rss2"),
        ("globalvoices", view("news", SearchKind::News), "https://globalvoices.org/feed/"),
        ("hackernews", web("rust"), ""),
        ("hackernews", view("رست", SearchKind::Discussions), ""),
        ("github", web("best pizza"), ""),
        ("github", web("github tauri"), "https://api.github.com/search/repositories?q=tauri&per_page=10"),
        ("npm", web("react"), ""),
        ("npm", web("npm react"), "https://registry.npmjs.org/-/v1/search?text=react&size=10"),
        ("commons", web("صور أبراج الكويت"), "filetype%3Abitmap"),
        ("commons", view("dhow", SearchKind::Videos), "filetype%3Avideo+dhow"),
        ("commons", web("dhow"), ""),
        ("wiktionary", web("what is photosynthesis"), ""),
        ("wiktionary", web("meaning of Serendipity"), "https://en.wiktionary.org/api/rest_v1/page/definition/serendipity"),
        ("wiktionary", web("معنى كلمة قلم"), "https://en.wiktionary.org/api/rest_v1/page/definition/%D9%82%D9%84%D9%85"),
        ("wiktionary", web("define ../../x?y#z"), "https://en.wiktionary.org/api/rest_v1/page/definition/"),
    ] {
        let text = search.text.clone();
        let asked = first(id, search);
        assert!(if wanted.is_empty() { asked.is_empty() } else { asked.contains(wanted) }, "{id} {text}: {asked}");
    }
    // Newest first and between two days.
    let dated = Search { filters: [("order".to_string(), "date".to_string())].into(), from: Some(1_767_225_600_000.0), ..view("rust", SearchKind::Discussions) };
    assert!(first("hackernews", dated).ends_with("search_by_date?query=rust&tags=story&hitsPerPage=20&page=0&numericFilters=created_at_i%3E%3D1767225600"));
}

#[test]
fn encyclopedia_dictionary_and_facts() {
    let wiki = reply("wikipedia");
    assert_eq!((wiki.items.len(), wiki.items[0].url.as_str(), says_(&wiki.items[0])), (2, "https://en.wikipedia.org/wiki/Kuwait", "Country in West Asia. Kuwait is a sample & a country"));
    let about = wiki.about.unwrap();
    let picture = about.picture.unwrap();
    assert_eq!((about.title.as_str(), about.text.as_str()), ("Kuwait", "Kuwait is a sample country."));
    assert_eq!((picture.author.as_str(), picture.licence.as_str()), ("Sample Photographer", "CC BY-SA 4.0"));
    // What the extras are missing, the rest does without.
    let (search, had) = sample("wikipedia");
    let plain = read("wikipedia", search.clone(), &[&had[0], &json!("")]).unwrap();
    assert!(plain.about.is_none() && plain.items.len() == 2);
    let mut several = had[1].clone();
    several["type"] = json!("disambiguation");
    assert!(read("wikipedia", search.clone(), &[&had[0], &several]).unwrap().about.is_none());
    // A picture that is only quoted there isn't free, so nobody asks for it.
    let mut quoted = had[1].clone();
    quoted["originalimage"]["source"] = json!("https://upload.wikimedia.org/wikipedia/en/a/aa/Poster.jpg");
    let bytes = [had[0].to_string().into_bytes(), quoted.to_string().into_bytes()];
    assert!(with(search, &[], |a| source("wikipedia").ask(a, &bytes)).is_empty());
    let asks = |picture: &str| {
        let mut summary = had[1].clone();
        summary["originalimage"]["source"] = json!(picture);
        let bytes = [had[0].to_string().into_bytes(), summary.to_string().into_bytes()];
        with(sample("wikipedia").0, &[], |a| source("wikipedia").ask(a, &bytes)).first().map(|r| r.url.clone()).unwrap_or_default()
    };
    for picture in ["https://upload.wikimedia.org/wikipedia/commons/a/aa/A_b.jpg?utm_source=x", "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/aa/A_b.jpg/330px-A_b.jpg"] {
        assert!(asks(picture).ends_with("titles=File%3AA_b.jpg"), "{}", asks(picture));
    }
    assert_eq!(asks("https://evil.example/wikipedia/commons/a/aa/A_b.jpg"), "");
    assert_eq!(source("wikipedia").suggestions(had[0].to_string().as_bytes()), ["Kuwait", "Kuwait City"]);
    assert!(source("wikipedia").suggest("الكو", None).unwrap().url.starts_with("https://ar.wikipedia.org/w/rest.php/v1/search/title?q="));
    assert!(source("wikipedia").suggest("k", None).is_none());

    let fact = reply("wikidata").answers.remove(0);
    assert_eq!((fact.kind.as_str(), fact.asked.as_str(), fact.text[0].text.as_str(), fact.url.as_str()), ("fact", "Kuwait: Population", "4,800,000 (2023)", "https://www.wikidata.org/wiki/Q817"));
    // Everything about it, when nothing is named: and dates only as exact as they are known.
    let row = |p: &str, more: Value| {
        let mut row = json!({"p": {"value": format!("http://www.wikidata.org/prop/{p}")}});
        more.as_object().unwrap().iter().for_each(|(k, v)| row[k.as_str()] = v.clone());
        row
    };
    let rows = json!({"results": {"bindings": [
        row("P571", json!({"v": {"value": "1961-01-01T00:00:00Z"}, "e": {"value": "9"}})),
        row("P2046", json!({"v": {"value": "17818000000"}})),
        row("P36", json!({"v": {"value": "http://www.wikidata.org/entity/Q1"}, "vLabel": {"value": "مدينة عينة"}})),
        row("P38", json!({"v": {"value": "http://www.wikidata.org/entity/Q2"}, "vLabel": {"value": "Q2"}})),
        row("P1082", json!({"v": {"value": "NaN"}}))]}});
    let found = json!({"search": [{"id": "Q817", "label": "الكويت", "match": {"text": "الكويت"}}]});
    let card = read("wikidata", view("الكويت", SearchKind::Web), &[&found, &rows]).unwrap().cards.remove(0);
    assert_eq!(card.data["facts"], json!([["العاصمة", "مدينة عينة"], ["المساحة", "17,818 كم²"], ["التأسيس", "1961"]]));
    // Something else that only has the word in it, and an id that is no id.
    for wrong in [json!({"search": [{"id": "Q1", "label": "Kuwait City"}]}), json!({"search": [{"id": "Q1 } x", "label": "kuwait"}]}), json!({"search": []})] {
        let bytes = [wrong.to_string().into_bytes()];
        assert!(ask("kuwait", |a| source("wikidata").ask(a, &bytes)).is_empty(), "{wrong}");
    }
    // Every word that asks for a fact is written as questions are read.
    let asked = |t: &str| ask(t, |a| source("wikidata").ask(a, &[json!({"search": [{"id": "Q5", "label": "sample"}]}).to_string().into_bytes()]).first().map(|r| r.url.clone()).unwrap_or_default());
    for (text, property) in [("capital of sample", "P36"), ("who is the prime minister of sample", "P6"), ("when was sample born", "P569"), ("عاصمة sample", "P36"), ("رئيس وزراء sample", "P6"), ("كم عدد سكان sample", "P1082"), ("رئيس sample", "P35")] {
        let url = asked(text);
        assert!(url.contains(&format!("p%3A{property}+")) && url.matches("%28p%3AP").count() == 1, "{text}: {url}");
    }

    let card = reply("wiktionary").cards.remove(0);
    assert_eq!(card.data, json!({"word": "serendipity", "senses": [{"part": "noun", "text": "A sample of luck.", "example": "It was serendipity."}]}));
    assert_eq!(card.url, "https://en.wiktionary.org/wiki/serendipity");
    assert_eq!(read("wiktionary", view("define qzx", SearchKind::Web), &[&json!("")]).unwrap(), Reply::default());
}

#[test]
fn pictures_have_an_author_a_licence_and_manners() {
    let commons = reply("commons");
    assert_eq!(commons.items.iter().map(title).collect::<Vec<_>>(), ["Kuwait Towers sample", "Second sample"]);
    let picture = commons.items[0].picture.clone().unwrap();
    assert_eq!((picture.author.as_str(), picture.licence.as_str(), picture.width), ("Sample Photographer", "CC BY-SA 4.0", 4000));
    assert!(commons.more && commons.items[0].date.is_some() && commons.items[1].length == Some(61));
    let (search, had) = sample("commons");
    assert_eq!(read("commons", Search { safe: Safe::Off, ..search.clone() }, &[&had[0]]).unwrap().items.len(), 3);
    // Without a licence, or from another place, it isn't shown.
    let mut wrong = had[0].clone();
    wrong["query"]["pages"]["9"]["imageinfo"][0]["extmetadata"]["LicenseShortName"] = Value::Null;
    wrong["query"]["pages"]["7"]["imageinfo"][0]["thumburl"] = json!("https://upload.wikimedia.org.evil.example/x.jpg");
    assert!(read("commons", search.clone(), &[&wrong]).unwrap().items.is_empty());
    assert!(read("commons", search.clone(), &[&json!({"batchcomplete": ""})]).unwrap().items.is_empty());
    assert!(read("commons", search, &[&json!({"error": {"code": "maxlag"}})]).unwrap_err().contains("busy"));
    // On the web page they are a part of it.
    let group = read("commons", view("pictures of kuwait towers", SearchKind::Web), &[&had[0]]).unwrap();
    assert!(group.items.is_empty() && group.groups[0].kind == SearchKind::Images);
    let openverse = reply("openverse").items.remove(0).picture.unwrap();
    assert_eq!((openverse.licence.as_str(), openverse.author.as_str()), ("CC BY-SA 4.0", "Sample Person"));
}

#[test]
fn news_talk_and_code() {
    let news = reply("globalvoices");
    assert_eq!(news.items.len(), 1, "a link to elsewhere stays out");
    let story = &news.items[0];
    assert_eq!((title(story), says_(story)), ("A sample story about Kuwait & the sea", "People “talk” about it. (Sample Writer, Global Voices, CC BY)"));
    assert_eq!(story.date, when("2026-12-30T10:00:00Z"));
    assert_eq!(read("globalvoices", view("x", SearchKind::News), &[&json!("<rss></rss>")]).unwrap(), Reply::default());
    for (id, url) in [("hackernews", "https://news.ycombinator.com/item?id=123"), ("github", "https://github.com/sample/pdf"), ("npm", "https://www.npmjs.com/package/sample-pad"), ("crates", "https://crates.io/crates/sample-json")] {
        let reply = reply(id);
        assert_eq!(reply.items[0].url, url);
        // Nobody's name or address comes along.
        let all = format!("{reply:?}");
        assert!(!all.contains("example.org") && !all.contains("Sample Person") && !all.contains("sample_person"), "{all}");
    }
    assert_eq!(says_(&reply("github").items[0]), "Reads PDF (Rust, MIT, 1200 stars)");
    assert_eq!(title(&reply("stackexchange").items[0]), "A sample \"question\"");
    assert_eq!(reply("gdelt").items[0].date, when("2027-01-02T09:15:00Z"));
    assert_eq!(reply("sepia").items[0].length, Some(75));
    assert_eq!(says_(&reply("openfoodfacts").items[0]), "Sample, 500 g, Nutri-Score C");
}

#[test]
fn weather_where_it_was_asked_for() {
    let place = |t: &str| first("weather", view(t, SearchKind::Web));
    for (text, at) in [
        ("weather", "latitude=29.37&longitude=47.98"),
        ("طقس السالمية", "latitude=29.37&longitude=47.98"),
        ("weather tokyo tomorrow", "latitude=35.70&longitude=139.70"),
        ("حالة الجو في دبي اليوم", "latitude=25.20&longitude=55.30"),
        ("temperature in london", "latitude=51.50&longitude=-0.10"),
        ("weather in bergen", "https://geocoding-api.open-meteo.com/v1/search?name=bergen&"),
    ] {
        assert!(place(text).contains(at), "{text}: {}", place(text));
    }
    for text in ["weather app", "purple rain", "temperature of the sun", "weather api github", "sunset kuwait", "كويت"] {
        assert_eq!(place(text), "", "{text}");
    }
    let near = Search { near: Some("29.12,48.13".into()), ..view("weather near me", SearchKind::Web) };
    assert!(first("weather", near).contains("latitude=29.12&longitude=48.13"));
    let card = reply("weather").cards.remove(0);
    assert_eq!((card.title.as_str(), card.at, &card.data["now"]["sky"]), ("Kuwait City", Some(NOW), &json!("rain")));
    assert_eq!(card.data["hours"], json!([{"at": NOW, "temp": 18.2, "rain": 0.35}, {"at": NOW + 3_600_000.0, "temp": 18.9, "rain": 0.0}]));
    assert_eq!(card.data["days"][0]["low"], json!(9.1));
    assert!(card.gap.is_none());
    // A town nobody knows is told, and a town that is known gets its name.
    let bergen = view("weather in bergen", SearchKind::Web);
    assert!(read("weather", bergen.clone(), &[&json!({"generationtime_ms": 1})]).unwrap_err().contains("bergen"));
    let town = json!({"results": [{"name": "Bergen", "latitude": 60.39, "longitude": 5.32, "country": "Norway"}]});
    assert_eq!(read("weather", bergen, &[&town, &sample("weather").1[0]]).unwrap().cards[0].title, "Bergen, Norway");
    let mut mad = sample("weather").1.remove(0);
    mad["current"]["temperature_2m"] = json!(900);
    assert!(read("weather", view("weather", SearchKind::Web), &[&mad]).is_err());
}

#[test]
fn money_is_understood() {
    let understood = |text: &str, region: &str| with(Search { region: Some(region.into()), ..view(text, SearchKind::Web) }, &[], money::understood);
    for (text, region, wanted) in [
        ("kwd to usd", "KW", Some((1.0, "KWD", "USD"))),
        ("100 kwd in usd", "KW", Some((100.0, "KWD", "USD"))),
        ("how much is 1,500 euros in dinar", "KW", Some((1500.0, "EUR", "KWD"))),
        ("10 dinar to dollar", "BH", Some((10.0, "BHD", "USD"))),
        ("سعر الدولار اليوم", "KW", Some((1.0, "USD", "KWD"))),
        ("١٠٠ دينار كويتي كم ريال سعودي", "KW", Some((100.0, "KWD", "SAR"))),
        ("سعر صرف الجنيه المصري مقابل الدينار الكويتي", "KW", Some((1.0, "EGP", "KWD"))),
        ("dollar rate", "US", None),
        ("dinar price", "KW", Some((1.0, "KWD", "USD"))),
        ("bitcoin", "KW", Some((1.0, "BTC", "KWD"))),
        ("سعر البيتكوين", "KW", Some((1.0, "BTC", "KWD"))),
        ("TRY to KWD", "KW", Some((1.0, "TRY", "KWD"))),
        ("try to usd", "KW", None),
        ("dollar tree", "KW", None),
        ("euro 2024", "KW", Some((2024.0, "EUR", "KWD"))),
        ("euro 2024 final", "KW", None),
        ("pound cake recipe", "KW", None),
        ("bitcoin mining explained", "KW", None),
        ("price of iphone in usd", "KW", None),
        ("usd to usd", "KW", None),
    ] {
        assert_eq!(understood(text, region), wanted, "{text} {region}");
    }
    let card = reply("frankfurter").cards.remove(0);
    assert_eq!((card.kind.as_str(), card.data["value"].as_f64(), card.data["amount"].as_f64(), card.at), ("currency", Some(3.3), Some(100.0), when("2027-01-01")));
    assert!((card.data["change"].as_f64().unwrap() - 10.0).abs() < 1e-9 && card.data["span"] == "29d" && card.data["past"].as_array().unwrap().len() == 3);
    let card = reply("exchange-api").cards.remove(0);
    assert_eq!((card.kind.as_str(), card.data["value"].as_f64(), card.at), ("crypto", Some(30000.5), when("2027-01-02")));
    assert!(card.data.get("past").is_none() && card.gap.is_some());
    // Only what the first one lacks goes to the second, and its second address is asked when the first is silent.
    assert!(first("exchange-api", view("kwd to usd", SearchKind::Web)).is_empty() && first("frankfurter", view("bitcoin", SearchKind::Web)).is_empty());
    assert!(ask("bitcoin", |a| source("exchange-api").ask(a, &[vec![]]))[0].url.starts_with("https://latest.currency-api.pages.dev/"));
    for wrong in [json!(0), json!(-1), json!("3"), Value::Null] {
        assert!(read("exchange-api", view("bitcoin", SearchKind::Web), &[&json!({"date": "2027-01-02", "btc": {"kwd": wrong}})]).is_err());
    }
}

#[test]
fn brave_keeps_its_order_gets_our_rules_and_says_that_it_has_no_kuwait() {
    let reply = reply("brave");
    assert!(reply.items.is_empty(), "they would be mixed with ours");
    assert_eq!(reply.groups[0].items.iter().map(title).collect::<Vec<_>>(), ["museum.example", "Sample & museum"]);
    assert_eq!((reply.notes[0].kind.as_str(), reply.notes[0].what.as_str(), reply.more), ("region", "Brave Search", true));
    assert!(read("brave", view("x", SearchKind::Web), &[&json!({"query": {"original": "x"}})]).unwrap().groups[0].items.is_empty());

    let rules = crate::rules::Rules::new(
        &[vanta_core::api::search::Weighed { domain: "docs.example".into(), weight: 2 }, vanta_core::api::search::Weighed { domain: "b.example".into(), weight: -1 }],
        &["spam.example".into()],
        crate::rules::Lens::read("! name: Sample\nhigher a.example/guide 3\n|https://x$discard,intitle\n$downrank=2").ok(),
    );
    let goggles = rules.goggles();
    assert_eq!(goggles, ["$discard,site=spam.example\n$boost=4,site=docs.example\n$downrank=2,site=b.example", "/guide$boost=3,site=a.example\n|https://x$discard,intitle\n$downrank=2"]);
    // They mean the same when they are read again.
    assert!(goggles.iter().all(|g| crate::rules::Lens::read(&format!("! name: x\n{g}")).is_ok()));
    let search = Search { from: Some(1_767_225_600_000.0), safe: Safe::Strict, page: 2, ..view("متاحف الكويت after:2026-01-01", SearchKind::Web) };
    let request = with(search, &goggles, |a| source("brave").ask(a, &[])).remove(0);
    for part in ["/res/v1/web/search?", "&country=ALL&", "&safesearch=strict&", "&search_lang=ar", "&freshness=2026-01-01to2027-01-02", "&offset=1&", "&goggles=%24discard%2Csite%3Dspam.example"] {
        assert!(request.url.contains(part), "{part}: {}", request.url);
    }
    assert!(!request.url.contains("after") && !request.url.contains("sample-key"));
    assert_eq!(request.headers[0], ("X-Subscription-Token".to_string(), "sample-key-1".to_string()));
    assert!(request.headers.contains(&("X-Loc-Country".to_string(), "KW".to_string())));

    // Through a service: only the question goes there, without where the person is, and no key is known here.
    let served = all(&Setup { service: "https://search.example.org/".into(), ..Default::default() }).into_iter().find(|s| s.about().id == "brave").unwrap();
    let near = Search { near: Some("29.37,47.98".into()), ..view("museums", SearchKind::Web) };
    let request = with(near, &goggles, |a| served.ask(a, &[])).remove(0);
    assert_eq!(request.url, "https://search.example.org/v1/ask/brave");
    let body: keyed::Question = serde_json::from_slice(&request.body.unwrap()).unwrap();
    assert_eq!((body.search.text.as_str(), body.search.near, body.goggles), ("museums", None, goggles));
    assert_eq!(keyed::ids(), ["brave", "openverse"]);
    assert!(ask("x", |a| keyed::request("mojeek", a, "k")).is_none() && ask("x", |a| keyed::request("github", a, "k")).is_none());
}

#[test]
fn text_from_outside_is_only_text() {
    for (from, to) in [
        ("a <b>bold</b> word", "a bold word"),
        ("one<br>two<p>three</p>four", "one two three four"),
        ("<script>alert(1)</script>x<style>.a{}</style>y", "xy"),
        ("&lt;script&gt;", "<script>"),
        ("&#1575;&#x644; &amp;amp; &unknown; &#xD800; &#99999999999;", "ال &amp; &unknown; &#xD800; &#99999999999;"),
        ("1 < 2 and 3 > 2", "1 < 2 and 3 > 2"),
        ("open <a href=\"x", "open"),
        ("\u{202e}evil\u{202c}\0\u{200b}", "evil"),
        ("  a \n\t b  ", "a b"),
        ("كلمة<b>واحدة</b>", "كلمةواحدة"),
    ] {
        assert_eq!(clean(from, 100), to, "{from}");
    }
    assert_eq!(clean("abcdef", 3), "abc…");
    assert_eq!(clean("abc", 3), "abc");
    let begun = std::time::Instant::now();
    for piece in ["<", "<a", "&", "&#", "<script>", "</", " ", "<p>"] {
        clean(&piece.repeat(300_000), 400);
    }
    assert!(begun.elapsed().as_secs() < 5, "{:?}", begun.elapsed());
    for bad in ["javascript:alert(1)", "data:text/html,x", "file:///etc/passwd", "https://a:b@example.com/", "https://localhost/", "//x.example", "", "https://"] {
        assert_eq!(link(bad), None, "{bad}");
    }
    assert!(link_on("https://evilgithub.com/", "github.com").is_none() && link_on("http://github.com/", "github.com").is_none());
    for (text, time) in [("2026-12-30T10:00:00Z", true), ("2026-12-30", true), ("Wed, 30 Dec 2026 10:00:00 +0000", true), ("soon", false), ("2026-13-01", false), ("", false)] {
        assert_eq!(when(text).is_some(), time, "{text}");
    }
}

/// Puts `new` in the place of every value below `old`, one after the other.
fn spoiled(old: &Value, new: &Value) -> Vec<Value> {
    let mut out = vec![new.clone()];
    match old {
        Value::Object(map) => {
            for (name, value) in map {
                out.extend(spoiled(value, new).into_iter().map(|v| {
                    let mut map = map.clone();
                    map.insert(name.clone(), v);
                    Value::Object(map)
                }));
            }
        }
        Value::Array(list) => {
            for (n, value) in list.iter().enumerate() {
                out.extend(spoiled(value, new).into_iter().map(|v| {
                    let mut list = list.clone();
                    list[n] = v;
                    Value::Array(list)
                }));
            }
        }
        _ => {}
    }
    out
}

/// Whatever comes, what goes on is clean: real addresses, short texts, no marks and no hidden signs.
fn is_clean(id: &str, reply: &Reply) {
    let all = reply.items.iter().chain(reply.groups.iter().flat_map(|g| &g.items));
    for item in all {
        assert!(link(&item.url).is_some(), "{id}: {}", item.url);
        for text in [title(item), says_(item)] {
            assert!(text.chars().count() <= 700 && !text.contains(['\0', '\u{202e}']), "{id}: {text}");
        }
        if let Some(picture) = &item.picture {
            assert!(PICTURES.iter().any(|p| picture.small.starts_with(&format!("{p}/"))) && !picture.licence.is_empty(), "{id}: {picture:?}");
        }
    }
    for card in &reply.cards {
        assert!(card.url.starts_with("https://") && !card.data.is_null() && card.at.is_some_and(f64::is_finite), "{id}: {card:?}");
    }
    assert!(reply.answers.iter().all(|a| a.url.starts_with("https://")) && serde_json::to_string(&reply.cards).unwrap().len() < 200_000);
}

#[test]
fn broken_and_hostile_answers_do_no_harm() {
    let evil = json!("<script>alert(1)</script>\u{202e}\0<img src=x onerror=alert(1)>javascript:alert(1)");
    let long = json!("ا<b>".repeat(20_000));
    let new = [Value::Null, json!(-1), json!(1e308), json!(true), json!([]), json!({}), json!(""), evil.clone(), json!("javascript:alert(1)"), json!("9".repeat(400)), json!([[[]]])];
    for (id, search, had) in samples() {
        let source = source(id);
        with(search, &[], |a| {
            for round in 0..had.len() {
                let good: Vec<Vec<u8>> = had[..round].iter().map(|h| h.to_string().into_bytes()).collect();
                let mut answers: Vec<Vec<u8>> = ["", "{", "null", "[]", "{}", "<html><title>429 Too Many Requests</title></html>", "\u{feff}", "0"].iter().map(|t| t.as_bytes().to_vec()).collect();
                answers.push(vec![0xff; 1000]);
                answers.push("[".repeat(100_000).into_bytes());
                let whole = had[round].to_string().into_bytes();
                answers.extend((1..8).map(|n| whole[..whole.len() * n / 8].to_vec()));
                for value in new.iter().chain([&long].into_iter().take(1)) {
                    answers.extend(spoiled(&had[round], value).into_iter().map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string).into_bytes()));
                }
                for answer in answers {
                    let mut all = good.clone();
                    all.push(answer);
                    assert!(source.ask(a, &all).len() <= 1);
                    source.suggestions(all.last().unwrap());
                    if let Ok(reply) = source.read(a, &all) {
                        is_clean(id, &reply);
                    }
                }
            }
            // Something else answered in its place. That is said, not taken for an empty list.
            for other in ["", "<html></html>", "null", "[1, 2]"] {
                let optional = id == "wiktionary" && other.is_empty();
                assert!(optional || source.read(a, &[other.as_bytes().to_vec()]).is_err(), "{id} took {other:?} for an answer");
            }
            assert!(source.read(a, &[]).is_err() || id == "wiktionary");
        });
    }
    // Feeds aren't JSON, so they are spoiled by hand.
    for piece in ["<item>", "]]>", "<![CDATA[", "</item>", "<link>", "</title>", "&", "<title>"] {
        for feed in [RSS.replace(piece, ""), RSS.replace(piece, &piece.repeat(50)), format!("<rss>{}", piece.repeat(50_000))] {
            if let Ok(reply) = read("globalvoices", view("x", SearchKind::News), &[&json!(feed)]) {
                is_clean("globalvoices", &reply);
            }
        }
    }
    let many = json!({"hits": vec![sample("hackernews").1[0]["hits"][0].clone(); 5000]});
    assert_eq!(read("hackernews", sample("hackernews").0, &[&many]).unwrap().items.len(), MOST);
}

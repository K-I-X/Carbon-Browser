//! What money is worth. Two sources, and a card is always from one of them alone: their numbers differ a little.
use super::{CHANGED, Said, about, address, json, names, when};
use crate::source::{Ask, Reply, Request, Source};
use serde_json::{Value, json};
use vanta_core::api::{
    Millis,
    search::{Card, SearchKind, Source as About},
};

/// Code and names in the plain form. Names of several words come before the one alone that they end with.
const COINS: &[(&str, &str)] = &[
    ("KWD", "kwd|kuwaiti dinar|kuwaiti dinars|kuwait dinar|دينار كويتي|الدينار الكويتي|د ك"),
    ("USD", "usd|us dollar|us dollars|dollar|dollars|american dollar|دولار امريكي|الدولار الامريكي|دولار|الدولار"),
    ("EUR", "eur|euro|euros|يورو|اليورو"),
    ("GBP", "gbp|british pound|pound sterling|pounds sterling|pound|pounds|جنيه استرليني|الجنيه الاسترليني|باوند"),
    ("SAR", "sar|saudi riyal|saudi riyals|riyal|riyals|ريال سعودي|الريال السعودي|ريال|الريال"),
    ("AED", "aed|uae dirham|emirati dirham|dirham|dirhams|درهم اماراتي|الدرهم الاماراتي|درهم|الدرهم"),
    ("QAR", "qar|qatari riyal|ريال قطري|الريال القطري"),
    ("BHD", "bhd|bahraini dinar|دينار بحريني|الدينار البحريني"),
    ("OMR", "omr|omani rial|omani riyal|ريال عماني|الريال العماني"),
    ("IQD", "iqd|iraqi dinar|دينار عراقي|الدينار العراقي"),
    ("JOD", "jod|jordanian dinar|دينار اردني|الدينار الاردني"),
    ("EGP", "egp|egyptian pound|egyptian pounds|جنيه مصري|الجنيه المصري|جنيه|الجنيه"),
    ("LBP", "lbp|lebanese pound|lebanese lira|ليره لبنانيه|الليره اللبنانيه"),
    ("TRY", "turkish lira|lira|ليره تركيه|الليره التركيه|ليره|الليره"),
    ("IRR", "irr|iranian rial|تومان|ريال ايراني"),
    ("INR", "inr|indian rupee|indian rupees|rupee|rupees|روبيه هنديه|الروبيه الهنديه|روبيه|الروبيه"),
    ("PKR", "pkr|pakistani rupee|pakistani rupees|روبيه باكستانيه|الروبيه الباكستانيه"),
    ("BDT", "bdt|bangladeshi taka|taka|تاكا"),
    ("LKR", "lkr|sri lankan rupee"),
    ("NPR", "npr|nepalese rupee"),
    ("PHP", "philippine peso|philippine pesos|peso|pesos|بيزو فلبيني|بيزو"),
    ("IDR", "idr|indonesian rupiah|rupiah|روبيه اندونيسيه"),
    ("THB", "thb|thai baht|baht|بات تايلندي|بات"),
    ("MYR", "myr|ringgit|malaysian ringgit|رينغيت"),
    ("SGD", "sgd|singapore dollar|دولار سنغافوري"),
    ("CNY", "cny|rmb|yuan|chinese yuan|renminbi|يوان|اليوان|يوان صيني"),
    ("JPY", "jpy|yen|japanese yen|ين ياباني|الين الياباني|ين"),
    ("KRW", "krw|korean won|south korean won|وون"),
    ("HKD", "hkd|hong kong dollar"),
    ("CHF", "chf|swiss franc|swiss francs|franc|فرنك سويسري|الفرنك السويسري"),
    ("SEK", "sek|swedish krona"),
    ("NOK", "nok|norwegian krone"),
    ("DKK", "dkk|danish krone"),
    ("PLN", "pln|polish zloty|zloty"),
    ("CZK", "czk|czech koruna"),
    ("HUF", "huf|hungarian forint|forint"),
    ("RUB", "rub|russian ruble|russian rubles|ruble|rubles|روبل|روبل روسي"),
    ("CAD", "cad|canadian dollar|canadian dollars|دولار كندي|الدولار الكندي"),
    ("AUD", "aud|australian dollar|australian dollars|دولار استرالي"),
    ("NZD", "nzd|new zealand dollar"),
    ("ZAR", "zar|south african rand|rand"),
    ("BRL", "brl|brazilian real"),
    ("MXN", "mxn|mexican peso"),
    ("MAD", "moroccan dirham|درهم مغربي"),
    ("TND", "tnd|tunisian dinar|دينار تونسي"),
    ("DZD", "dzd|algerian dinar|دينار جزايري"),
    ("NGN", "ngn|naira|nigerian naira"),
    ("KES", "kes|kenyan shilling"),
    ("ETB", "etb|ethiopian birr|birr"),
    ("GEL", "gel|georgian lari|lari"),
    ("AZN", "azn|azerbaijani manat|manat"),
];
/// Only the daily list of exchange-api has these.
const CRYPTO: &[(&str, &str)] = &[
    ("BTC", "btc|bitcoin|bitcoins|بتكوين|البتكوين|بيتكوين|البيتكوين"),
    ("ETH", "eth|ethereum|ether|ايثيريوم|الايثيريوم|ايثريوم"),
    ("SOL", "solana|سولانا"),
    ("XRP", "xrp|ripple|ريبل"),
    ("DOGE", "doge|dogecoin|دوجكوين"),
    ("BNB", "bnb|binance coin"),
    ("ADA", "cardano|كاردانو"),
    ("USDT", "usdt|tether|تيثر"),
    ("LTC", "ltc|litecoin|لايتكوين"),
];
/// What people there pay with, where a coin's name alone means it: a dinar in Bahrain isn't one of Kuwait.
const HOME: &[(&str, &str)] = &[
    ("KW", "KWD"), ("BH", "BHD"), ("SA", "SAR"), ("AE", "AED"), ("QA", "QAR"), ("OM", "OMR"), ("IQ", "IQD"), ("JO", "JOD"), ("EG", "EGP"), ("TR", "TRY"), ("IN", "INR"), ("PK", "PKR"),
    ("GB", "GBP"), ("JP", "JPY"), ("CN", "CNY"), ("CH", "CHF"), ("CA", "CAD"), ("AU", "AUD"), ("DE", "EUR"), ("FR", "EUR"), ("IT", "EUR"), ("ES", "EUR"), ("NL", "EUR"), ("IE", "EUR"),
];
/// Words that ask for a price, and those that may stand beside it.
const PRICE: &str = "price|rate|exchange rate|rates|worth|value|convert|converter|exchange|currency|today|now|live|سعر|اسعار|صرف|سعر الصرف|سعر صرف|قيمه|تحويل|اليوم|الان|كم يساوي|كم|يساوي";
const BESIDE: &str = "to|in|into|how much is|how many|how much|what is the|what is|of|per|equals|current|calculator|vs|against|الي|مقابل|ب|في|ل|عمله|حول";

#[derive(Debug, PartialEq, Clone)]
struct Wanted {
    amount: f64,
    from: &'static str,
    to: &'static str,
    crypto: bool,
}

/// `dinar` alone is the one of the country.
fn of_home(home: &'static str, code: &'static str, word: &str) -> &'static str {
    let kind = |names: &[&str]| names.iter().any(|n| word.trim_start_matches("ال") == *n);
    let same: &[&str] = if kind(&["dinar", "dinars", "دينار"]) {
        &["KWD", "BHD", "IQD", "JOD"]
    } else if kind(&["dollar", "dollars", "دولار"]) {
        &["USD", "CAD", "AUD"]
    } else if kind(&["riyal", "riyals", "ريال"]) {
        &["SAR", "QAR", "OMR"]
    } else if kind(&["pound", "pounds"]) {
        &["GBP", "EGP"]
    } else if kind(&["rupee", "rupees", "روبيه"]) {
        &["INR", "PKR"]
    } else {
        return code;
    };
    if same.contains(&home) { home } else { code }
}

fn wanted(ask: &Ask) -> Option<Wanted> {
    if ask.search.kind != SearchKind::Web || ask.search.page > 1 || !ask.query.sites.is_empty() {
        return None;
    }
    let home = ask.search.region.as_deref().and_then(|r| HOME.iter().find(|h| h.0 == r)).map_or("USD", |h| h.1);
    let mut said = Said::of(ask);
    if said.words.len() > 12 {
        return None;
    }
    // Every coin that is named, in the order of the question.
    let mut named: Vec<(usize, &'static str, bool)> = vec![];
    let mut amount = None;
    let (mut at, mut left) = (0, vec![]);
    let words: Vec<String> = said.words.iter().map(|w| w.1.clone()).collect();
    while at < words.len() {
        let coin = (1..=3).rev().filter(|n| at + n <= words.len()).find_map(|n| {
            let name = words[at..at + n].join(" ");
            let of = |list: &'static [(&str, &str)]| list.iter().find(|c| c.1.split('|').any(|x| x == name)).map(|c| c.0);
            // A few codes are words too, so these count only as they are written: `TRY`.
            let typed = said.words[at].0.as_str();
            let code = || COINS.iter().chain(CRYPTO).map(|c| c.0).find(|c| n == 1 && *c == typed);
            let alone = || (name == "dinar" || name == "dinars" || name == "دينار" || name == "الدينار").then_some("KWD");
            let code = of(COINS).or_else(|| of(CRYPTO)).or_else(alone).or_else(code)?;
            Some((n, of_home(home, code, &name)))
        });
        if let Some((n, code)) = coin {
            named.push((at, code, CRYPTO.iter().any(|c| c.0 == code)));
            at += n;
            continue;
        }
        let number = words[at].replace(',', "").parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0 && *n < 1e15);
        match number {
            Some(n) if amount.is_none() => amount = Some(n),
            _ => left.push(said.words[at].clone()),
        }
        at += 1;
    }
    said.words = left;
    let price = said.take(PRICE).is_some();
    said.take_all(PRICE);
    said.take_all(BESIDE);
    if !said.thing().is_empty() {
        return None;
    }
    let (from, to) = match named[..] {
        [(_, from, _), (_, to, _)] => (from, to),
        // One alone needs a word or a number that says that its price is meant. A name like bitcoin is enough for that.
        [(_, one, crypto)] if price || amount.is_some() || crypto && ask.query.place.is_none() => (one, if one == home { "USD" } else { home }),
        _ => return None,
    };
    let is_crypto = |code: &str| CRYPTO.iter().any(|c| c.0 == code);
    (from != to).then_some(Wanted { amount: amount.unwrap_or(1.0), from, to, crypto: is_crypto(from) || is_crypto(to) })
}

/// The question is about what money is worth, so nobody else has to be asked.
pub(super) fn is_meant(ask: &Ask) -> bool {
    wanted(ask).is_some()
}

fn card(wanted: &Wanted, value: f64, at: Millis, url: &str) -> Card {
    let kind = if wanted.crypto { "crypto" } else { "currency" };
    let data = json!({"value": value, "from": wanted.from, "to": wanted.to, "amount": wanted.amount});
    Card { kind: kind.into(), title: format!("{} / {}", wanted.from, wanted.to), data, url: url.into(), at: Some(at), ..Default::default() }
}

fn is_rate(rate: &f64) -> bool {
    rate.is_finite() && *rate > 0.0
}

const SEES: &str = "It gets which currencies you ask about, not your question, and this computer's internet address.";

/// Rates of more than fifty central banks, among them Kuwait's, once a day.
pub struct Frankfurter;

impl Source for Frankfurter {
    fn about(&self) -> About {
        About { sees: SEES.into(), filters: names(&["safe"]), ..about("frankfurter", "Frankfurter", &[SearchKind::Web], "Daily rates by Frankfurter, from central banks", "https://frankfurter.dev/") }
    }

    fn cards(&self, ask: &Ask) -> Vec<&'static str> {
        wanted(ask).filter(|w| !w.crypto).map(|_| "currency").into_iter().collect()
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let Some(wanted) = wanted(ask).filter(|w| !w.crypto && had.is_empty()) else { return vec![] };
        let from = crate::time::day(ask.now - 30.0 * 86_400_000.0);
        vec![Request::get(address("https://api.frankfurter.dev/v2/rates", &[("base", wanted.from), ("quotes", wanted.to), ("from", &from)]))]
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let wanted = wanted(ask).ok_or(CHANGED)?;
        let rows = answer.as_array().ok_or(CHANGED)?;
        let mut past: Vec<(Millis, f64)> = rows
            .iter()
            .take(1000)
            .filter(|r| r["base"] == wanted.from && r["quote"] == wanted.to)
            .filter_map(|r| Some((when(r["date"].as_str()?)?, r["rate"].as_f64().filter(is_rate)?)))
            .collect();
        past.sort_by(|a, b| a.0.total_cmp(&b.0));
        past.dedup_by_key(|p| p.0);
        let (Some(first), Some(last)) = (past.first().copied(), past.last().copied()) else {
            return if rows.is_empty() { Ok(Reply::default()) } else { Err(CHANGED.into()) };
        };
        let mut card = card(&wanted, last.1, last.0, &format!("https://frankfurter.dev/currencies/{}/", wanted.from.to_lowercase()));
        let days = ((last.0 - first.0) / 86_400_000.0).round();
        if past.len() > 2 {
            card.data["change"] = json!((last.1 / first.1 - 1.0) * 100.0);
            card.data["span"] = json!(format!("{days}d"));
            card.data["past"] = json!(past);
        }
        Ok(Reply { cards: vec![card], ..Default::default() })
    }
}

/// Crypto, once a day. It doesn't say where its numbers are from.
pub struct ExchangeApi;

impl Source for ExchangeApi {
    fn about(&self) -> About {
        About {
            sees: SEES.into(),
            filters: names(&["safe"]),
            ..about("exchange-api", "exchange-api, unofficial", &[SearchKind::Web], "Daily rates by exchange-api, CC0, unofficial", "https://github.com/fawazahmed0/exchange-api")
        }
    }

    fn cards(&self, ask: &Ask) -> Vec<&'static str> {
        wanted(ask).filter(|w| w.crypto).map(|_| "crypto").into_iter().collect()
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let Some(wanted) = wanted(ask).filter(|w| w.crypto) else { return vec![] };
        let file = format!("v1/currencies/{}.min.json", wanted.from.to_lowercase());
        match had {
            [] => vec![Request { spare: true, ..Request::get(format!("https://cdn.jsdelivr.net/npm/@fawazahmed0/currency-api@latest/{file}")) }],
            [first] if first.is_empty() => vec![Request::get(format!("https://latest.currency-api.pages.dev/{file}"))],
            _ => vec![],
        }
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer: Value = json(had.last().ok_or(CHANGED)?)?;
        let wanted = wanted(ask).ok_or(CHANGED)?;
        let rate = answer[wanted.from.to_lowercase()][wanted.to.to_lowercase()].as_f64().filter(is_rate).ok_or(CHANGED)?;
        let at = answer["date"].as_str().and_then(when).ok_or(CHANGED)?;
        let card = Card { gap: Some("A price of this minute. This one is renewed once a day.".into()), ..card(&wanted, rate, at, "https://github.com/fawazahmed0/exchange-api") };
        Ok(Reply { cards: vec![card], ..Default::default() })
    }
}

#[cfg(test)]
pub(super) fn understood(ask: &Ask) -> Option<(f64, &'static str, &'static str)> {
    wanted(ask).map(|w| (w.amount, w.from, w.to))
}

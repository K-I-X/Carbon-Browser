//! Cards that are worked out on this computer, so nobody is asked: sunrise and sunset, and public holidays in Kuwait.
use super::Said;
use crate::{
    places::{self, Place, Size},
    source::Ask,
    time,
};
use jiff::{Timestamp, tz::TimeZone};
use serde_json::json;
use vanta_core::api::{
    Millis,
    search::{Card, SearchKind},
};

/// Where the cities of `places` are, to a tenth of a degree: that is enough for the sun and the weather.
const POSITIONS: &[(&str, f64, f64)] = &[
    ("Kuwait City", 29.37, 47.98), ("Riyadh", 24.7, 46.7), ("Jeddah", 21.5, 39.2), ("Mecca", 21.4, 39.8), ("Medina", 24.5, 39.6), ("Dammam", 26.4, 50.1), ("Khobar", 26.3, 50.2),
    ("Dubai", 25.2, 55.3), ("Abu Dhabi", 24.5, 54.4), ("Sharjah", 25.3, 55.4), ("Doha", 25.3, 51.5), ("Manama", 26.2, 50.6), ("Muscat", 23.6, 58.4), ("Sanaa", 15.4, 44.2),
    ("Baghdad", 33.3, 44.4), ("Basra", 30.5, 47.8), ("Erbil", 36.2, 44.0), ("Tehran", 35.7, 51.4), ("Amman", 31.9, 35.9), ("Beirut", 33.9, 35.5), ("Damascus", 33.5, 36.3),
    ("Aleppo", 36.2, 37.2), ("Gaza", 31.5, 34.5), ("Jerusalem", 31.8, 35.2), ("Cairo", 30.0, 31.2), ("Alexandria", 31.2, 29.9), ("Khartoum", 15.5, 32.5), ("Casablanca", 33.6, -7.6),
    ("Marrakesh", 31.6, -8.0), ("Istanbul", 41.0, 29.0), ("Ankara", 39.9, 32.9), ("Trabzon", 41.0, 39.7), ("Mumbai", 19.1, 72.9), ("Delhi", 28.6, 77.2), ("Bangalore", 13.0, 77.6),
    ("Kochi", 9.9, 76.3), ("Karachi", 24.9, 67.0), ("Lahore", 31.5, 74.3), ("Islamabad", 33.7, 73.0), ("Dhaka", 23.8, 90.4), ("Manila", 14.6, 121.0), ("Bangkok", 13.8, 100.5),
    ("Kuala Lumpur", 3.1, 101.7), ("Jakarta", -6.2, 106.8), ("Bali", -8.7, 115.2), ("Beijing", 39.9, 116.4), ("Shanghai", 31.2, 121.5), ("Tokyo", 35.7, 139.7), ("Osaka", 34.7, 135.5),
    ("Seoul", 37.6, 127.0), ("London", 51.5, -0.1), ("Manchester", 53.5, -2.2), ("Edinburgh", 55.9, -3.2), ("Dublin", 53.3, -6.3), ("Paris", 48.9, 2.4), ("Berlin", 52.5, 13.4),
    ("Munich", 48.1, 11.6), ("Frankfurt", 50.1, 8.7), ("Hamburg", 53.6, 10.0), ("Vienna", 48.2, 16.4), ("Zurich", 47.4, 8.5), ("Geneva", 46.2, 6.1), ("Rome", 41.9, 12.5),
    ("Milan", 45.5, 9.2), ("Madrid", 40.4, -3.7), ("Barcelona", 41.4, 2.2), ("Lisbon", 38.7, -9.1), ("Amsterdam", 52.4, 4.9), ("Brussels", 50.8, 4.4), ("Stockholm", 59.3, 18.1),
    ("Oslo", 59.9, 10.8), ("Copenhagen", 55.7, 12.6), ("Helsinki", 60.2, 24.9), ("Warsaw", 52.2, 21.0), ("Prague", 50.1, 14.4), ("Budapest", 47.5, 19.0), ("Athens", 38.0, 23.7),
    ("Moscow", 55.8, 37.6), ("Kyiv", 50.5, 30.5), ("Tbilisi", 41.7, 44.8), ("Baku", 40.4, 49.9), ("New York", 40.7, -74.0), ("Washington DC", 38.9, -77.0), ("Boston", 42.4, -71.1),
    ("Miami", 25.8, -80.2), ("Atlanta", 33.7, -84.4), ("Chicago", 41.9, -87.6), ("Houston", 29.8, -95.4), ("Dallas", 32.8, -96.8), ("Austin Texas", 30.3, -97.7), ("Denver", 39.7, -105.0),
    ("Phoenix Arizona", 33.4, -112.1), ("Los Angeles", 34.1, -118.2), ("San Francisco", 37.8, -122.4), ("Seattle", 47.6, -122.3), ("Las Vegas", 36.2, -115.1), ("Honolulu", 21.3, -157.9),
    ("Toronto", 43.7, -79.4), ("Montreal", 45.5, -73.6), ("Vancouver", 49.3, -123.1), ("Mexico City", 19.4, -99.1), ("Sao Paulo", -23.6, -46.6), ("Rio de Janeiro", -22.9, -43.2),
    ("Buenos Aires", -34.6, -58.4), ("Sydney", -33.9, 151.2), ("Melbourne", -37.8, 145.0), ("Perth", -32.0, 115.9), ("Auckland", -36.8, 174.8), ("Johannesburg", -26.2, 28.0),
    ("Cape Town", -33.9, 18.4), ("Lagos", 6.5, 3.4), ("Nairobi", -1.3, 36.8), ("Addis Ababa", 9.0, 38.7),
];

/// Somewhere a card is about.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Spot {
    pub latitude: f64,
    pub longitude: f64,
    /// In the language of the question.
    pub name: String,
    /// Empty when it isn't known.
    pub zone: &'static str,
}

fn spot(place: &Place, arabic: bool) -> Option<Spot> {
    let of = |name: &str| POSITIONS.iter().find(|p| p.0 == name);
    let show = |p: &Place| if arabic { p.arabic } else { p.name }.to_string();
    let (at, name) = match place.size {
        Size::City => (of(place.name)?, show(place)),
        // All of Kuwait lies within half a degree, and so does its weather.
        Size::Area => (of("Kuwait City")?, show(place)),
        // A country stands for the city of its time zone; one with several zones for none.
        Size::Country => {
            let city = POSITIONS.iter().filter_map(|p| Some((p, places::find(p.0)?))).find(|(_, c)| c.country == place.country && !place.zone.is_empty())?;
            (city.0, show(city.1))
        }
    };
    Some(Spot { latitude: at.1, longitude: at.2, name, zone: if place.zone.is_empty() { places::find(at.0)?.zone } else { place.zone } })
}

/// Where the person means: the place in the question, else where they said they are.
pub(super) fn whereabouts(ask: &Ask) -> Option<Spot> {
    let arabic = ask.query.speaks == "ar";
    if let Some((place, _)) = &ask.query.place {
        return spot(place, arabic);
    }
    let near = ask.search.near.as_deref().map(str::trim).filter(|n| !n.is_empty());
    match near {
        Some(near) => match near.split_once(',').and_then(|(a, b)| Some((a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?))) {
            Some((latitude, longitude)) => {
                let good = latitude.abs() <= 90.0 && longitude.abs() <= 180.0;
                good.then(|| Spot { latitude, longitude, name: if arabic { "قربك" } else { "Near you" }.into(), zone: "" })
            }
            None => spot(places::find(near)?, arabic),
        },
        // A country this small is one place.
        None => ask.search.region.as_deref().filter(|r| matches!(*r, "KW" | "BH" | "QA")).and_then(|r| spot(places::find(places::name_of(r)?)?, arabic)),
    }
}

const SUN: &str = "sunrise|sunset|sun rise|sun set|sun times|الشروق|الغروب|شروق|غروب|شروق الشمس|غروب الشمس";
/// Words that may stand beside what a card is about without changing it.
pub(super) const BESIDE: &str = "today|now|tonight|tomorrow|this week|time|times|when is|what time is|what is the|whats the|what is|is|like|current|near me|اليوم|الان|الليله|غدا|باجر|بكره|هذا الاسبوع|وقت|موعد|متي|كم|ما|في";

/// What is left of a question besides these words and the place.
pub(super) fn rest(ask: &Ask, mut said: Said) -> String {
    said.take_all(BESIDE);
    if let Some((place, at)) = &ask.query.place {
        let words = ask.query.exact_words();
        let name = words.get(at.clone()).unwrap_or_default().join(" ");
        if !name.is_empty() {
            said.take(&name);
        }
        said.take_all(&format!("{}|{}", crate::words::key(place.name), crate::words::key(place.arabic)));
    }
    said.thing()
}

/// The sun is asked for, and nothing else.
pub(super) fn is_about_sun(ask: &Ask) -> bool {
    let mut said = Said::of(ask);
    said.take(SUN).is_some() && {
        said.take_all(SUN);
        rest(ask, said).is_empty()
    }
}

/// Everything that can be said without asking anybody.
pub fn cards(ask: &Ask) -> Vec<Card> {
    if ask.search.kind != SearchKind::Web || ask.search.page > 1 {
        return vec![];
    }
    [sun(ask), holidays(ask)].into_iter().flatten().collect()
}

fn sun(ask: &Ask) -> Option<Card> {
    let spot = is_about_sun(ask).then(|| whereabouts(ask))??;
    let zone = if spot.zone.is_empty() { None } else { TimeZone::get(spot.zone).ok() };
    // The day there, counted from noon so that the time zone doesn't change it.
    let offset = zone.map_or((spot.longitude / 15.0 * 3600.0).round(), |z| f64::from(stamp(ask.now).to_zoned_datetime(z).offset().seconds()));
    let ahead = if Said::of(ask).take("tomorrow|غدا|باجر|بكره").is_some() { 1.0 } else { 0.0 };
    let day = ((ask.now / 1000.0 + offset) / 86_400.0).floor() + ahead;
    let times = rise_and_set(day, spot.latitude, spot.longitude);
    let gap = if ask.query.speaks == "ar" { "لا تشرق الشمس أو لا تغرب هناك في هذا اليوم." } else { "The sun doesn't rise or doesn't set there on that day." };
    Some(Card {
        kind: "sun".into(),
        title: spot.name,
        data: times.map_or(serde_json::Value::Null, |(rise, set)| json!({"rise": rise, "set": set, "zone": spot.zone})),
        at: times.map(|_| ask.now),
        gap: times.is_none().then(|| gap.into()),
        ..Default::default()
    })
}

fn stamp(at: Millis) -> Timestamp {
    Timestamp::from_millisecond(at as i64).unwrap_or(Timestamp::UNIX_EPOCH)
}

/// When the sun rises and sets on a day (counted from 1970) at a place, to about two minutes. After the usual formula: the mean
/// anomaly of the sun, its place among the stars, and the angle at which its upper edge touches the horizon.
fn rise_and_set(day: f64, latitude: f64, longitude: f64) -> Option<(Millis, Millis)> {
    // Days since noon of 1 January 2000, at solar noon of that place.
    let noon = day - 10_957.0 - longitude / 360.0;
    let anomaly = (357.5291 + 0.985_600_28 * noon).rem_euclid(360.0).to_radians();
    let centre = 1.9148 * anomaly.sin() + 0.02 * (2.0 * anomaly).sin() + 0.0003 * (3.0 * anomaly).sin();
    let along = (anomaly.to_degrees() + centre + 180.0 + 102.9372).rem_euclid(360.0).to_radians();
    let highest = noon + 0.0053 * anomaly.sin() - 0.0069 * (2.0 * along).sin();
    let tilt = (along.sin() * 23.4397_f64.to_radians().sin()).asin();
    let wide = latitude.to_radians();
    let half = ((-0.833_f64).to_radians().sin() - wide.sin() * tilt.sin()) / (wide.cos() * tilt.cos());
    if !(-1.0..=1.0).contains(&half) {
        return None;
    }
    let half = half.acos().to_degrees() / 360.0;
    let at = |days: f64| ((days + 10_957.5) * 86_400_000.0).round();
    Some((at(highest - half), at(highest + half)))
}

/// Kuwait's public holidays. Three are fixed by law; the others follow the moon and a decision, so they are only expected.
fn holidays(ask: &Ask) -> Option<Card> {
    const WHICH: &str = "public holidays|public holiday|bank holidays|national holidays|official holidays|holidays|holiday|national day|liberation day|hala february|eid|eid al fitr|eid al adha|eid holiday|عطله|عطل|العطل الرسميه|عطله رسميه|العطله الرسميه|الاجازات الرسميه|اجازات رسميه|العيد الوطني|عيد التحرير|عيد الفطر|عيد الاضحي|العيد";
    let arabic = ask.query.speaks == "ar";
    let mut said = Said::of(ask);
    said.take(WHICH)?;
    said.take_all(WHICH);
    // Kuwait is meant when it is named or is where the person is.
    let country = ask.query.place.as_ref().map(|p| p.0.country).or(ask.search.region.as_deref());
    let this = time::year(ask.now);
    let year = (this - 1..=this + 3).find(|y| said.take(&y.to_string()).is_some());
    said.take_all("official|public|calendar|dates|date|list|next|upcoming|kuwaiti|الرسميه|الكويتيه|القادم|القادمه|جدول");
    if country != Some("KW") || !rest(ask, said).is_empty() {
        return None;
    }
    let year = year.unwrap_or(this);
    let today = time::day(ask.now);
    let fixed = [
        (format!("{year}-01-01"), "New Year's Day", "رأس السنة الميلادية", true),
        (format!("{year}-02-25"), "National Day", "العيد الوطني", true),
        (format!("{year}-02-26"), "Liberation Day", "عيد التحرير", true),
    ];
    let moon = [
        (7, 27, "Isra and Miraj", "الإسراء والمعراج"),
        (10, 1, "Eid al-Fitr, first day", "عيد الفطر، أول أيامه"),
        (12, 9, "Day of Arafat", "يوم عرفة"),
        (12, 10, "Eid al-Adha, first day", "عيد الأضحى، أول أيامه"),
        (1, 1, "Islamic New Year", "رأس السنة الهجرية"),
        (3, 12, "The Prophet's birthday", "المولد النبوي"),
    ];
    let mut days: Vec<(String, &str, &str, bool)> = fixed.into();
    // A year of the moon is eleven days shorter, so two or three of them touch one of the sun.
    let about = (f64::from(year) - 621.6) * 1.0307;
    for moon_year in (about as i64 - 1)..=(about as i64 + 2) {
        for (month, day, english, in_arabic) in moon {
            let date = time::day(by_the_moon(moon_year, month, day));
            if date.starts_with(&format!("{year}-")) {
                days.push((date, english, in_arabic, false));
            }
        }
    }
    days.sort();
    let (expected, past) = if arabic { ("متوقع", "مضى") } else { ("expected", "past") };
    let mut facts: Vec<(String, String)> = days
        .into_iter()
        .map(|(date, english, in_arabic, sure)| {
            let notes: Vec<&str> = [(!sure).then_some(expected), (date < today).then_some(past)].into_iter().flatten().collect();
            let notes = if notes.is_empty() { String::new() } else { format!(" ({})", notes.join(", ")) };
            (if arabic { in_arabic } else { english }.to_string(), format!("{date}{notes}"))
        })
        .collect();
    let (title, why) = if arabic {
        (format!("العطل الرسمية في الكويت {year}"), "تقرره رؤية الهلال وقرار الحكومة، وقد يتغير يومًا أو يومين")
    } else {
        (format!("Public holidays in Kuwait {year}"), "follows the moon and the government's decision, and can move by a day or two")
    };
    facts.push((format!("({expected})"), why.into()));
    Some(Card { kind: "holidays".into(), title, data: json!({"facts": facts}), at: Some(ask.now), ..Default::default() })
}

/// The day a date of the Islamic calendar is expected on, by the calendar with fixed months. It has two beginnings, a day apart; this
/// is the earlier one, which was right more often from 2022 to 2026 and never off by more than a day.
fn by_the_moon(year: i64, month: i64, day: i64) -> Millis {
    let julian = (11 * year + 3).div_euclid(30) + 354 * year + 30 * month - (month - 1) / 2 + day + 1_948_439 - 385;
    (julian - 2_440_588) as f64 * 86_400_000.0
}

#[cfg(test)]
mod tests {
    use super::super::tests::ask;
    use super::*;

    const DAY: f64 = 86_400_000.0;

    /// Hour and minute at a place.
    fn clock(at: f64, zone: &str) -> (i8, i8) {
        let clock = time::clock(zone, at).unwrap();
        (clock.hour, clock.minute)
    }

    #[test]
    fn the_sun_rises_when_the_almanac_says() {
        for (day, place, rise, set) in [
            ("2027-01-02", "Kuwait City", (6, 42), (17, 2)),
            ("2026-06-21", "Kuwait City", (4, 49), (18, 51)),
            ("2026-06-21", "London", (4, 43), (21, 21)),
            ("2026-12-21", "Sydney", (5, 41), (20, 5)),
            ("2026-03-20", "New York", (6, 59), (19, 8)),
        ] {
            let place = places::find(place).unwrap();
            let spot = spot(place, false).unwrap();
            let (up, down) = rise_and_set(time::date(day).unwrap() / DAY, spot.latitude, spot.longitude).unwrap();
            let minutes = |t: (i8, i8)| i32::from(t.0) * 60 + i32::from(t.1);
            for (is, should) in [(clock(up, place.zone), rise), (clock(down, place.zone), set)] {
                assert!((minutes(is) - minutes(should)).abs() <= 4, "{} {day}: {is:?}, not {should:?}", place.name);
            }
        }
        // Midsummer and midwinter far in the north.
        assert!(rise_and_set(time::date("2026-06-21").unwrap() / DAY, 69.6, 18.9).is_none());
        assert!(rise_and_set(time::date("2026-12-21").unwrap() / DAY, 69.6, 18.9).is_none());
    }

    #[test]
    fn every_city_has_a_position_that_fits_its_clock() {
        let cities: Vec<&Place> = places::every().filter(|p| p.size == Size::City).collect();
        assert!(cities.len() > 100);
        for place in cities {
            let spot = spot(place, false).unwrap_or_else(|| panic!("{} has no position", place.name));
            let zone = TimeZone::get(place.zone).unwrap();
            let ahead = f64::from(stamp(1_768_000_000_000.0).to_zoned_datetime(zone).offset().seconds()) / 3600.0;
            assert!((ahead - spot.longitude / 15.0).abs() < 2.7, "{}: {ahead} and {}", place.name, spot.longitude);
        }
    }

    #[test]
    fn a_card_comes_only_when_the_sun_is_meant() {
        for (text, name) in [
            ("sunset kuwait", "Kuwait City"),
            ("what time is sunset today", "Kuwait City"),
            ("sunrise in tokyo", "Tokyo"),
            ("وقت الغروب اليوم", "مدينة الكويت"),
            ("غروب الشمس في السالمية", "السالمية"),
        ] {
            let card = ask(text, cards);
            assert_eq!(card.iter().map(|c| (c.kind.as_str(), c.title.as_str())).collect::<Vec<_>>(), [("sun", name)], "{text}");
            let (rise, set) = (card[0].data["rise"].as_f64().unwrap(), card[0].data["set"].as_f64().unwrap());
            assert!(rise < set && set - rise < DAY && card[0].at.is_some() && card[0].gap.is_none());
        }
        for text in ["sunset boulevard", "before sunrise film", "طقس الكويت", "sunset overdrive kuwait price", "", "hotels"] {
            assert!(ask(text, cards).is_empty(), "{text}");
        }
        let rise = |text: &str| ask(text, cards)[0].data["rise"].as_f64().unwrap();
        assert!(rise("sunrise tomorrow") - rise("sunrise") > DAY / 2.0);
    }

    #[test]
    fn holidays_say_which_dates_are_certain() {
        let card = ask("kuwait public holidays 2027", cards).remove(0);
        let mut facts: Vec<(String, String)> = serde_json::from_value(card.data["facts"].clone()).unwrap();
        assert!(facts.pop().unwrap().1.contains("can move"));
        let of = |name: &str| facts.iter().find(|f| f.0.starts_with(name)).unwrap_or_else(|| panic!("{name}")).1.clone();
        assert_eq!((of("New Year").as_str(), of("National").as_str(), of("Liberation").as_str()), ("2027-01-01 (past)", "2027-02-25", "2027-02-26"));
        // Astronomers expect it on 9 or 10 March, and the other on 16 or 17 May.
        assert!(["2027-03-09 (expected)", "2027-03-10 (expected)"].contains(&of("Eid al-Fitr").as_str()), "{facts:?}");
        assert!(["2027-05-16 (expected)", "2027-05-17 (expected)"].contains(&of("Eid al-Adha").as_str()), "{facts:?}");
        assert!(facts.windows(2).all(|w| w[0].1 <= w[1].1) && card.gap.is_none());
        assert_eq!(ask("العطل الرسمية في الكويت", cards).len(), 1);
        assert_eq!(ask("عيد الفطر 2027", cards).len(), 1);
        for text in ["holidays in spain", "holiday inn kuwait", "eid cake recipe", "public holidays 1990"] {
            assert!(ask(text, cards).is_empty(), "{text}");
        }
    }

    #[test]
    fn the_moon_is_never_off_by_more_than_a_day() {
        let was = [
            ((1443, 10, 1), "2022-05-02"), ((1443, 12, 10), "2022-07-09"), ((1444, 10, 1), "2023-04-21"), ((1444, 12, 10), "2023-06-28"), ((1445, 10, 1), "2024-04-10"), ((1445, 12, 10), "2024-06-16"),
            ((1446, 1, 1), "2024-07-07"), ((1446, 7, 27), "2025-01-27"), ((1446, 10, 1), "2025-03-30"), ((1446, 12, 10), "2025-06-06"), ((1447, 10, 1), "2026-03-20"), ((1447, 12, 10), "2026-05-27"),
        ];
        let off: Vec<f64> = was.iter().map(|((y, m, d), date)| (by_the_moon(*y, *m, *d) - super::super::when(date).unwrap()) / DAY).collect();
        assert!(off.iter().all(|o| (-1.0..=0.0).contains(o)) && off.iter().filter(|o| **o == 0.0).count() == 8, "{off:?}");
    }
}

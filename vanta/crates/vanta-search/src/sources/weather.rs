//! The weather, from Open-Meteo. It gets a position and not the question.
use super::{CHANGED, Said, about, address, here, json, names, text};
use crate::source::{Ask, Reply, Request, Source};
use jiff::{civil::DateTime, tz::TimeZone};
use serde_json::{Value, json};
use vanta_core::api::{
    Millis,
    search::{Card, SearchKind, Source as About},
};

/// These alone ask for the weather.
const SURE: &str = "weather|weather forecast|طقس|الطقس|حاله الجو|حاله الطقس|الجو|توقعات الطقس|درجه الحراره|درجات الحراره";
/// These do when a place stands beside them.
const WITH_PLACE: &str = "temperature|forecast|rain|raining|hot|cold|humidity|wind|امطار|مطر|حراره|رطوبه|رياح";

pub struct OpenMeteo;

enum Wanted {
    Here(here::Spot),
    /// A town nobody here knows, as it was typed.
    Named(String),
}

fn wanted(ask: &Ask) -> Option<Wanted> {
    if ask.search.kind != SearchKind::Web || ask.search.page > 1 || !ask.query.sites.is_empty() {
        return None;
    }
    let mut said = Said::of(ask);
    let sure = said.take(SURE).is_some();
    if !sure && (ask.query.place.is_none() || said.take(WITH_PLACE).is_none()) {
        return None;
    }
    said.take_all(SURE);
    said.take_all(WITH_PLACE);
    // `weather in Bergen` names a town, `weather app` doesn't.
    let named = said.take("in|for|في").is_some();
    let rest = here::rest(ask, said);
    if rest.is_empty() {
        return here::whereabouts(ask).map(Wanted::Here);
    }
    // Its list of towns knows no Arabic names.
    (sure && named && ask.query.place.is_none() && rest.is_ascii() && rest.split(' ').count() <= 3).then_some(Wanted::Named(rest))
}

fn forecast(latitude: f64, longitude: f64) -> Request {
    // Two places after the point are a kilometre: nobody needs to know more exactly.
    let (latitude, longitude) = (format!("{latitude:.2}"), format!("{longitude:.2}"));
    Request::get(address(
        "https://api.open-meteo.com/v1/forecast",
        &[
            ("latitude", &latitude),
            ("longitude", &longitude),
            ("current", "temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m"),
            ("hourly", "temperature_2m,precipitation_probability"),
            ("daily", "weather_code,temperature_2m_max,temperature_2m_min"),
            ("timezone", "auto"),
        ],
    ))
}

/// The best town in the answer of the list of towns.
fn town(answer: &[u8]) -> Option<(f64, f64, String)> {
    let answer = json(answer).ok()?;
    let first = answer["results"].get(0)?;
    let at = (first["latitude"].as_f64()?, first["longitude"].as_f64()?);
    let name = [text(&first["name"], 80), text(&first["country"], 60)].into_iter().filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
    (at.0.abs() <= 90.0 && at.1.abs() <= 180.0).then_some((at.0, at.1, name))
}

fn sky(code: &Value) -> &'static str {
    match code.as_u64() {
        Some(0 | 1) => "clear",
        Some(2) => "cloudy",
        Some(3) => "overcast",
        Some(45 | 48) => "fog",
        Some(51..=57) => "drizzle",
        Some(61..=67 | 80..=82) => "rain",
        Some(71..=77 | 85 | 86) => "snow",
        Some(95..=99) => "storm",
        _ => "",
    }
}

/// Anything hotter or colder isn't weather.
fn degrees(value: &Value) -> Option<f64> {
    value.as_f64().filter(|t| (-100.0..=70.0).contains(t))
}

impl Source for OpenMeteo {
    fn about(&self) -> About {
        About {
            sees: "It gets the position of a town, not your question, and this computer's internet address.".into(),
            filters: names(&["safe"]),
            ..about("weather", "Open-Meteo", &[SearchKind::Web], "Weather data by Open-Meteo.com, CC BY 4.0; towns by GeoNames", "https://open-meteo.com/")
        }
    }

    fn cards(&self, ask: &Ask) -> Vec<&'static str> {
        wanted(ask).map(|_| "weather").into_iter().collect()
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        match (wanted(ask), had) {
            (Some(Wanted::Here(spot)), []) => vec![forecast(spot.latitude, spot.longitude)],
            (Some(Wanted::Named(name)), []) => vec![Request::get(address("https://geocoding-api.open-meteo.com/v1/search", &[("name", &name), ("count", "1"), ("language", "en"), ("format", "json")]))],
            (Some(Wanted::Named(_)), [towns]) => town(towns).map(|(a, b, _)| forecast(a, b)).into_iter().collect(),
            _ => vec![],
        }
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let (title, answer) = match (wanted(ask), had) {
            (Some(Wanted::Here(spot)), [answer]) => (spot.name, answer),
            (Some(Wanted::Named(_)), [towns, answer]) => (town(towns).map(|t| t.2).unwrap_or_default(), answer),
            (Some(Wanted::Named(name)), [_]) => return Err(format!("It doesn't know a town called {name}.")),
            _ => return Err(CHANGED.into()),
        };
        let answer = json(answer)?;
        let zone = answer["timezone"].as_str().and_then(|z| Some((z, TimeZone::get(z).ok()?))).ok_or(CHANGED)?;
        // Its times are those of the place and don't say so.
        let at = |value: &Value| -> Option<Millis> { Some(value.as_str()?.parse::<DateTime>().ok()?.to_zoned_datetime(zone.1.clone()).ok()?.timestamp().as_millisecond() as Millis) };
        let now = &answer["current"];
        let temp = degrees(&now["temperature_2m"]).ok_or(CHANGED)?;
        let time = at(&now["time"]).ok_or(CHANGED)?;
        let (hourly, daily) = (&answer["hourly"], &answer["daily"]);
        let count = |list: &Value| list["time"].as_array().map_or(0, |t| t.len().min(200));
        let hours: Vec<Value> = (0..count(hourly))
            .filter_map(|n| {
                let (hour, warm) = (at(&hourly["time"][n])?, degrees(&hourly["temperature_2m"][n])?);
                let rain = hourly["precipitation_probability"][n].as_f64().unwrap_or(0.0).clamp(0.0, 100.0) / 100.0;
                (hour + 3_600_000.0 > time).then(|| json!({"at": hour, "temp": warm, "rain": rain}))
            })
            .take(24)
            .collect();
        let days: Vec<Value> = (0..count(daily))
            .filter_map(|n| {
                let (low, high) = (degrees(&daily["temperature_2m_min"][n])?, degrees(&daily["temperature_2m_max"][n])?);
                Some(json!({"at": at(&daily["time"][n])?, "low": low, "high": high, "sky": sky(&daily["weather_code"][n])}))
            })
            .take(7)
            .collect();
        let gap = (hours.is_empty() || days.is_empty()).then(|| "The forecast is missing.".to_string());
        let data = json!({
            "now": {"temp": temp, "feels": degrees(&now["apparent_temperature"]), "sky": sky(&now["weather_code"]), "wind": now["wind_speed_10m"].as_f64(), "humidity": now["relative_humidity_2m"].as_f64()},
            "hours": hours, "days": days, "zone": zone.0,
        });
        let card = Card { kind: "weather".into(), title, data, url: "https://open-meteo.com/".into(), at: Some(time), gap, ..Default::default() };
        Ok(Reply { cards: vec![card], ..Default::default() })
    }
}

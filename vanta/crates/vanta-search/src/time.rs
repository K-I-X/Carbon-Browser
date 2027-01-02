//! Dates in questions and the time somewhere, from the time zones inside the program.
use jiff::{Timestamp, civil, tz::TimeZone};
use vanta_core::api::Millis;

pub fn year(at: Millis) -> i16 {
    stamp(at).to_zoned_datetime(TimeZone::UTC).year()
}

/// `2026-05-01`
pub fn day(at: Millis) -> String {
    stamp(at).to_zoned_datetime(TimeZone::UTC).date().to_string()
}

fn stamp(at: Millis) -> Timestamp {
    Timestamp::from_millisecond(at as i64).unwrap_or(Timestamp::UNIX_EPOCH)
}

/// The first moment of `2024`, `2024-05` or `2024-05-01`, also with `/`.
pub fn date(text: &str) -> Option<Millis> {
    let text = crate::words::fold(text.trim());
    let mut parts = text.split(['-', '/']);
    let year: i16 = parts.next().filter(|y| y.len() == 4)?.parse().ok()?;
    let month = parts.next().map_or(Ok(1), str::parse).ok()?;
    let day = parts.next().map_or(Ok(1), str::parse).ok()?;
    if parts.next().is_some() {
        return None;
    }
    let day = civil::Date::new(year, month, day).ok()?;
    Some(day.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp().as_millisecond() as Millis)
}

/// The clock and the day in a zone.
pub struct Clock {
    pub hour: i8,
    pub minute: i8,
    pub day: i8,
    pub month: i8,
    pub year: i16,
    /// 0 is Monday.
    pub weekday: usize,
    /// Like `+03:00`.
    pub ahead: String,
}

pub fn clock(zone: &str, now: Millis) -> Option<Clock> {
    let there = stamp(now).to_zoned_datetime(TimeZone::get(zone).ok()?);
    let minutes = there.offset().seconds() / 60;
    Some(Clock {
        hour: there.hour(),
        minute: there.minute(),
        day: there.day(),
        month: there.month(),
        year: there.year(),
        weekday: there.weekday().to_monday_zero_offset() as usize,
        ahead: format!("{}{:02}:{:02}", if minutes < 0 { '-' } else { '+' }, minutes.abs() / 60, minutes.abs() % 60),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_clocks() {
        assert_eq!(date("2024"), Some(1_704_067_200_000.0));
        assert_eq!(date("2024-02-29"), Some(1_709_164_800_000.0));
        assert_eq!(date("٢٠٢٤/٢"), Some(1_706_745_600_000.0));
        for wrong in ["", "24", "2024-13", "2024-02-30", "2024-1-1-1", "x", "2024-"] {
            assert_eq!(date(wrong), None, "{wrong}");
        }
        assert_eq!(year(1_704_067_200_000.0), 2024);
        assert_eq!(year(f64::NAN), 1970);
        let kuwait = clock("Asia/Kuwait", 1_704_067_200_000.0).unwrap();
        assert_eq!((kuwait.hour, kuwait.day, kuwait.weekday, kuwait.ahead.as_str()), (3, 1, 0, "+03:00"));
        // Summer time there.
        assert_eq!(clock("Europe/London", 1_719_792_000_000.0).unwrap().ahead, "+01:00");
    }
}

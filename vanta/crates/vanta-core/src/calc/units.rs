//! Unit conversions: `5 ft 11 in to cm`.
use super::{Answer, number::Number, sum, written};
use std::{collections::HashMap, sync::LazyLock};

/// What it measures, how it is written, its names, and its size in the first unit of the same kind, as a sum. Names are
/// looked up as typed first, so `Mb` (megabit) and `MB` (megabyte) stay apart, and then in small letters.
const UNITS: &[(char, &str, &str, &str)] = &[
    // Length
    ('l', "m", "m|metre|metres|meter|meters", "1"),
    ('l', "km", "km|kms|kilometre|kilometres|kilometer|kilometers", "1000"),
    ('l', "cm", "cm|centimetre|centimetres|centimeter|centimeters", "0.01"),
    ('l', "mm", "mm|millimetre|millimetres|millimeter|millimeters", "0.001"),
    ('l', "µm", "um|µm|μm|micron|microns|micrometre|micrometres|micrometer|micrometers", "1e-6"),
    ('l', "nm", "nm|nanometre|nanometres|nanometer|nanometers", "1e-9"),
    ('l', "in", "in|inch|inches|\"|″|”", "0.0254"),
    ('l', "ft", "ft|foot|feet|'|′|’", "0.3048"),
    ('l', "yd", "yd|yds|yard|yards", "0.9144"),
    ('l', "mi", "mi|mile|miles", "1609.344"),
    ('l', "nmi", "nmi|nautical mile|nautical miles", "1852"),
    ('l', "ly", "ly|light year|light years|lightyear|lightyears", "9460730472580800"),
    ('l', "AU", "au|astronomical unit|astronomical units", "149597870700"),
    // Mass
    ('m', "kg", "kg|kgs|kilo|kilos|kilogram|kilograms|kilogramme|kilogrammes", "1"),
    ('m', "g", "g|gram|grams|gramme|grammes", "0.001"),
    ('m', "mg", "mg|milligram|milligrams", "1e-6"),
    ('m', "µg", "ug|µg|μg|mcg|microgram|micrograms", "1e-9"),
    ('m', "t", "t|tonne|tonnes|metric ton|metric tons", "1000"),
    ('m', "lb", "lb|lbs|pound|pounds", "0.45359237"),
    ('m', "oz", "oz|ounce|ounces", "0.45359237/16"),
    ('m', "st", "st|stone|stones", "0.45359237*14"),
    ('m', "US tons", "ton|tons|us ton|us tons|short ton|short tons", "0.45359237*2000"),
    // Temperature, in kelvin. Where its scale starts is in `start`.
    ('t', "K", "k|kelvin|kelvins", "1"),
    ('t', "°C", "c|°c|℃|celsius|centigrade|degrees celsius|degree celsius|degrees c|deg c", "1"),
    ('t', "°F", "f|°f|℉|fahrenheit|degrees fahrenheit|degree fahrenheit|degrees f|deg f", "5/9"),
    // Data
    ('d', "B", "B|byte|bytes", "1"),
    ('d', "bits", "bit|bits", "1/8"),
    ('d', "kbit", "kbit|Kb|kilobit|kilobits", "1e3/8"),
    ('d', "Mbit", "Mb|mbit|megabit|megabits", "1e6/8"),
    ('d', "Gbit", "Gb|gbit|gigabit|gigabits", "1e9/8"),
    ('d', "Tbit", "Tb|tbit|terabit|terabits", "1e12/8"),
    ('d', "kB", "kb|kilobyte|kilobytes", "1e3"),
    ('d', "MB", "mb|megabyte|megabytes", "1e6"),
    ('d', "GB", "gb|gigabyte|gigabytes", "1e9"),
    ('d', "TB", "tb|terabyte|terabytes", "1e12"),
    ('d', "PB", "pb|petabyte|petabytes", "1e15"),
    ('d', "KiB", "kib|kibibyte|kibibytes", "2^10"),
    ('d', "MiB", "mib|mebibyte|mebibytes", "2^20"),
    ('d', "GiB", "gib|gibibyte|gibibytes", "2^30"),
    ('d', "TiB", "tib|tebibyte|tebibytes", "2^40"),
    // Time
    ('s', "s", "s|sec|secs|second|seconds", "1"),
    ('s', "ms", "ms|msec|millisecond|milliseconds", "0.001"),
    ('s', "µs", "us|µs|μs|microsecond|microseconds", "1e-6"),
    ('s', "ns", "ns|nanosecond|nanoseconds", "1e-9"),
    ('s', "min", "min|mins|minute|minutes", "60"),
    ('s', "h", "h|hr|hrs|hour|hours", "3600"),
    ('s', "days", "d|day|days", "86400"),
    ('s', "weeks", "wk|week|weeks", "604800"),
    // An ordinary year, and a twelfth of it.
    ('s', "months", "month|months", "365*86400/12"),
    ('s', "years", "yr|yrs|year|years", "365*86400"),
    // Speed
    ('v', "m/s", "m/s|mps|metres per second|meters per second|metre per second|meter per second", "1"),
    ('v', "km/h", "km/h|kmh|kph|kmph|kilometres per hour|kilometers per hour", "1/3.6"),
    ('v', "mph", "mph|mi/h|miles per hour", "1609.344/3600"),
    ('v', "ft/s", "ft/s|fps|feet per second", "0.3048"),
    ('v', "knots", "kn|kt|knot|knots", "1852/3600"),
    // Area
    ('a', "m²", "m²|m2|m^2|sq m|sqm|square metre|square metres|square meter|square meters", "1"),
    ('a', "cm²", "cm²|cm2|cm^2|sq cm|square centimetre|square centimetres|square centimeter|square centimeters", "0.0001"),
    ('a', "mm²", "mm²|mm2|mm^2|sq mm|square millimetre|square millimetres|square millimeter|square millimeters", "1e-6"),
    ('a', "km²", "km²|km2|km^2|sq km|square kilometre|square kilometres|square kilometer|square kilometers", "1e6"),
    ('a', "ft²", "ft²|ft2|ft^2|sq ft|sqft|square foot|square feet", "0.3048^2"),
    ('a', "in²", "in²|in2|in^2|sq in|square inch|square inches", "0.0254^2"),
    ('a', "yd²", "yd²|yd2|yd^2|sq yd|square yard|square yards", "0.9144^2"),
    ('a', "mi²", "mi²|mi2|mi^2|sq mi|square mile|square miles", "1609.344^2"),
    ('a', "ha", "ha|hectare|hectares", "10000"),
    ('a', "acres", "acre|acres", "4046.8564224"),
    // Volume, with the American kitchen's sizes
    ('c', "L", "l|litre|litres|liter|liters", "1"),
    ('c', "mL", "ml|millilitre|millilitres|milliliter|milliliters", "0.001"),
    ('c', "cL", "cl|centilitre|centilitres|centiliter|centiliters", "0.01"),
    ('c', "dL", "dl|decilitre|decilitres|deciliter|deciliters", "0.1"),
    ('c', "m³", "m³|m3|m^3|cubic metre|cubic metres|cubic meter|cubic meters", "1000"),
    ('c', "cm³", "cm³|cm3|cm^3|cc|cubic centimetre|cubic centimetres|cubic centimeter|cubic centimeters", "0.001"),
    ('c', "ft³", "ft³|ft3|ft^3|cu ft|cubic foot|cubic feet", "28.316846592"),
    ('c', "in³", "in³|in3|in^3|cu in|cubic inch|cubic inches", "0.016387064"),
    ('c', "gal", "gal|gallon|gallons|us gallon|us gallons", "3.785411784"),
    ('c', "imp gal", "imp gal|imperial gallon|imperial gallons|uk gallon|uk gallons", "4.54609"),
    ('c', "qt", "qt|quart|quarts", "3.785411784/4"),
    ('c', "pt", "pt|pint|pints", "3.785411784/8"),
    ('c', "imp pt", "imp pt|imperial pint|imperial pints|uk pint|uk pints", "4.54609/8"),
    ('c', "cups", "cup|cups", "3.785411784/16"),
    ('c', "fl oz", "fl oz|floz|fluid ounce|fluid ounces", "3.785411784/128"),
    ('c', "tbsp", "tbsp|tablespoon|tablespoons", "3.785411784/256"),
    ('c', "tsp", "tsp|teaspoon|teaspoons", "3.785411784/768"),
    // Angle
    ('g', "°", "°|deg|degree|degrees", "1"),
    ('g', "rad", "rad|radian|radians", "180/pi"),
    ('g', "turns", "turn|turns|revolution|revolutions", "360"),
    ('g', "grad", "grad|grads|gradian|gradians|gon", "0.9"),
    ('g', "arcmin", "arcmin|arcminute|arcminutes", "1/60"),
    ('g', "arcsec", "arcsec|arcsecond|arcseconds", "1/3600"),
    // Energy
    ('e', "J", "j|joule|joules", "1"),
    ('e', "kJ", "kj|kilojoule|kilojoules", "1000"),
    ('e', "MJ", "mj|megajoule|megajoules", "1e6"),
    ('e', "cal", "cal|calorie|calories", "4.184"),
    ('e', "kcal", "kcal|kilocalorie|kilocalories", "4184"),
    ('e', "Wh", "wh|watt hour|watt hours", "3600"),
    ('e', "kWh", "kwh|kilowatt hour|kilowatt hours", "3600000"),
    ('e', "BTU", "btu|btus", "1055.05585262"),
    ('e', "eV", "ev|electronvolt|electronvolts", "1.602176634e-19"),
];

#[derive(Clone, Copy)]
struct Unit {
    kind: char,
    symbol: &'static str,
    size: Number,
}

impl Unit {
    /// Where nought is on this scale, for temperatures.
    fn start(&self) -> Option<Number> {
        match self.symbol {
            "°C" => sum::value("273.15"),
            "°F" => sum::value("459.67*5/9"),
            _ => Some(Number::whole(0)),
        }
    }
}

static BY_NAME: LazyLock<HashMap<&str, Unit>> = LazyLock::new(|| {
    let mut all = HashMap::new();
    for (kind, symbol, names, size) in UNITS {
        // The test below makes sure that every size is a sum.
        let Some(size) = sum::value(size) else { continue };
        for name in names.split('|') {
            all.insert(name, Unit { kind: *kind, symbol, size });
        }
    }
    all
});

fn unit(name: &str) -> Option<Unit> {
    let name = name.trim();
    BY_NAME.get(name).or_else(|| BY_NAME.get(name.to_lowercase().as_str())).copied()
}

/// An amount in the base unit, and the kind of unit it was in.
type Amount = (char, Number);

pub fn convert(text: &str) -> Option<Answer> {
    let (at, word) = [" in ", " to ", " into ", " as ", "->"].iter().filter_map(|w| Some((text.rfind(w)?, w))).max()?;
    let (left, right) = (text[..at].trim(), text[at + word.len()..].trim());
    let ((kind, amount), into) = match (amount(left), unit(right)) {
        (Some(amount), Some(into)) => (amount, into),
        // "ounces in a pound"
        _ => (amount(right)?, unit(left)?),
    };
    let result = amount.over(into.size)?.minus(into.start()?.over(into.size)?)?;
    (kind == into.kind).then(|| written(result, into.symbol))
}

fn amount(text: &str) -> Option<Amount> {
    if let Some(name) = ["a ", "an ", "one "].iter().find_map(|a| text.strip_prefix(a)) {
        return in_base(Number::whole(1), unit(name)?);
    }
    several(text).or_else(|| {
        // `2*3 m`: the longest ending that is a unit, and a sum before it.
        let ends = text.char_indices().skip(1).map(|(at, _)| text.split_at(at));
        let (sum, unit) = ends.filter(|(sum, _)| !sum.ends_with(char::is_alphabetic)).find_map(|(sum, end)| Some((sum, unit(end)?)))?;
        in_base(sum::value(sum)?, unit)
    })
}

/// `5 ft 11 in`, `1 h 30 min`: each number with its unit, all of one kind.
fn several(text: &str) -> Option<Amount> {
    let (minus, mut rest) = text.strip_prefix(['-', '−']).map_or((false, text), |rest| (true, rest));
    let mut total: Option<Amount> = None;
    while !rest.is_empty() {
        let number = rest.find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',')).filter(|n| *n > 0)?;
        let (digits, after) = rest.split_at(number);
        let (name, next) = after.split_at(after.find(|c: char| c.is_ascii_digit()).unwrap_or(after.len()));
        let value = sum::value(digits)?;
        let value = if minus { value.negative() } else { value };
        let (kind, part) = in_base(value, unit(name)?)?;
        total = Some(match total {
            None => (kind, part),
            Some((same, sum)) if same == kind && kind != 't' => (kind, sum.plus(part)?),
            _ => return None,
        });
        rest = next.trim_start();
    }
    total
}

fn in_base(value: Number, unit: Unit) -> Option<Amount> {
    let amount = value.times(unit.size)?.plus(unit.start()?)?;
    // Nothing is colder than nought kelvin.
    (unit.kind != 't' || !amount.is_below_zero()).then_some((unit.kind, amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_has_a_size_and_every_name_one_meaning() {
        let mut names = std::collections::HashSet::new();
        for (_, symbol, all, size) in UNITS {
            assert!(sum::value(size).is_some_and(|n| n.float() > 0.0), "{symbol}");
            for name in all.split('|') {
                assert!(names.insert(name), "{name} is there twice");
            }
            assert!(unit(symbol).is_some_and(|u| u.symbol == *symbol), "{symbol} finds itself");
        }
    }
}

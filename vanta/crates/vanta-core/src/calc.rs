//! Sums and unit conversions, for the address bar and the command palette. Numbers stay exact fractions as long as they
//! can, so 0.1 + 0.2 is 0.3. Currencies aren't here: they need a live source.
mod number;
mod sum;
mod units;

use number::Number;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// For reading: `1,234.5 km`. Starts with `≈` when digits were cut off.
    pub text: String,
    /// For pasting: `1234.5`.
    pub copy: String,
}

/// `None` when the text isn't a sum or a conversion: words, a plain number, a date, a phone number.
pub fn answer(text: &str) -> Option<Answer> {
    let text = text.trim().trim_end_matches(['=', '?']).trim_end();
    let lower = text.to_lowercase();
    let asked = ["what is ", "what's ", "how much is ", "how many ", "calculate ", "convert ", "="];
    let skip = asked.iter().find(|a| lower.starts_with(**a)).map_or(0, |a| a.len());
    // Lowering can change the length of other alphabets' letters, and those are never a sum.
    let text = text.get(skip..)?.trim();
    if text.is_empty() || text.len() > 200 {
        return None;
    }
    units::convert(text).or_else(|| sum::work_out(text).map(|n| written(n, "")))
}

fn written(number: Number, unit: &str) -> Answer {
    let (copy, exact) = number.digits();
    let about = if exact { "" } else { "≈ " };
    let space = if unit.is_empty() || unit == "°" { "" } else { " " };
    Answer { text: format!("{about}{}{space}{unit}", number::grouped(&copy)), copy }
}

#[cfg(test)]
mod tests {
    use super::answer;

    fn says(text: &str) -> String {
        answer(text).unwrap_or_else(|| panic!("{text} has no answer")).text
    }

    #[test]
    fn sums() {
        for (sum, is) in [
            ("2+2", "4"),
            ("0.1+0.2", "0.3"),
            ("1/3*3", "1"),
            ("2 + 3 * 4", "14"),
            ("(2+3)*4", "20"),
            ("2(3+4)", "14"),
            ("-2^2", "-4"),
            ("2^-1", "0.5"),
            ("2^3^2", "512"),
            ("2**10", "1,024"),
            ("10/4", "2.5"),
            ("10 / 3", "≈ 3.33333333333"),
            ("7 mod 3", "1"),
            ("-7 mod 3", "2"),
            ("3 × 4 ÷ 2 − 1", "5"),
            ("1,234.5 * 2", "2,469"),
            ("3,5 + 1", "4.5"),
            ("1e3 + 1", "1,001"),
            (".5 + .25", "0.75"),
            ("1.1*1.1", "1.21"),
            ("4.35*100", "435"),
            ("99999999 * 99999999", "9,999,999,800,000,001"),
            ("5!", "120"),
            ("3!!", "720"),
            ("what is 15 * 3?", "45"),
            ("= 1 + 1 =", "2"),
            ("0.1^3", "0.001"),
            ("1-0.9", "0.1"),
            ("--2 + 1", "3"),
        ] {
            assert_eq!(says(sum), is, "{sum}");
        }
    }

    #[test]
    fn percent() {
        for (sum, is) in [
            ("200 + 10%", "220"),
            ("200 - 10%", "180"),
            ("200 * 10%", "20"),
            ("10% of 200", "20"),
            ("15% of 80 + 1", "13"),
            ("50%", "0.5"),
            ("19.99 + 19%", "23.7881"),
            ("100 + 10% + 10%", "121"),
        ] {
            assert_eq!(says(sum), is, "{sum}");
        }
    }

    #[test]
    fn functions() {
        for (sum, is) in [
            ("sqrt(16)", "4"),
            ("√2", "≈ 1.41421356237"),
            ("sqrt(0.25)", "0.5"),
            ("sqrt 9 + 1", "4"),
            ("cbrt(27)", "3"),
            ("sin(30°)", "0.5"),
            ("sin(pi)", "0"),
            ("cos(60 deg)", "0.5"),
            ("tan(45°)", "1"),
            ("ln(e)", "1"),
            ("log(1000)", "3"),
            ("log2(8)", "3"),
            ("abs(-3)", "3"),
            ("round(2.5)", "3"),
            ("floor(-2.5)", "-3"),
            ("ceil(2.1)", "3"),
            ("max(1, 2, 3)", "3"),
            ("min(4,2)", "2"),
            ("2pi", "≈ 6.28318530718"),
            ("8^(1/3)", "2"),
        ] {
            assert_eq!(says(sum), is, "{sum}");
        }
    }

    #[test]
    fn units() {
        for (asked, is) in [
            ("1 mile in km", "1.609344 km"),
            ("5 ft 11 in to cm", "180.34 cm"),
            ("5'11\" in cm", "180.34 cm"),
            ("10 km to miles", "≈ 6.21371192237 mi"),
            ("convert 2.5 lb to kg", "1.133980925 kg"),
            ("how many ounces in a pound", "16 oz"),
            ("72 f to c", "≈ 22.2222222222 °C"),
            ("100°C in °F", "212 °F"),
            ("-40 c to f", "-40 °F"),
            ("0 celsius to kelvin", "273.15 K"),
            ("3 GB in MB", "3,000 MB"),
            ("1 GiB to MB", "1,073.741824 MB"),
            ("8 Mbit in MB", "1 MB"),
            ("90 minutes in hours", "1.5 h"),
            ("2 weeks to days", "14 days"),
            ("1 h 30 min in s", "5,400 s"),
            ("100 km/h to mph", "≈ 62.1371192237 mph"),
            ("10 m/s in km/h", "36 km/h"),
            ("1 acre to m2", "4,046.8564224 m²"),
            ("1 m² in cm²", "10,000 cm²"),
            ("1 gallon in litres", "3.785411784 L"),
            ("250 ml in cups", "≈ 1.05668820943 cups"),
            ("180 degrees to radians", "≈ 3.14159265359 rad"),
            ("1 turn in degrees", "360°"),
            ("1 kWh in joules", "3,600,000 J"),
            ("500 kcal to kJ", "2,092 kJ"),
            ("2*3 m in cm", "600 cm"),
            ("10 in to cm", "25.4 cm"),
            ("1 in in cm", "2.54 cm"),
        ] {
            assert_eq!(says(asked), is, "{asked}");
        }
        assert_eq!(answer("1 GiB to MB").unwrap().copy, "1073.741824");
    }

    #[test]
    fn everything_else_has_no_answer() {
        for text in [
            "", "otters", "what is 3.5", "2024", "3.5", "-5", "2024-05-01", "555-123-4567", "+1 555 1234", "1/0", "0^-1", "5 mod 0",
            "sqrt(-1)", "ln(0)", "2 +", "(2+3", "2+3)", "1.2.3", "192.168.1.1", "10 km in kg", "5 usd in eur", "e", "pi day", "c++",
            "10 apples", "3 m", "iphone 15", "windows 11", "200!", "1e999", "a+b", "rtx 4080", "0x80070005", "0x1A + 1", "1 2", "10:30", "max()", "-300 c to f",
            "500 days of summer", "1,2,3", "in", "to", "day to day", "c to f", "9^9^9^9", "ＡＢＣ", "İ+1",
        ] {
            assert_eq!(answer(text), None, "{text}");
        }
        assert_eq!(answer(&"(".repeat(199)), None);
        assert_eq!(answer(&"-".repeat(150)), None);
    }

    /// Text from anywhere goes through here on every key, so it must never panic.
    #[test]
    fn nothing_typed_can_break_it() {
        let parts = ["1", "9".repeat(40).leak(), ".", ",", "+", "-", "*", "/", "^", "%", "(", ")", "!", "sin", " ", "m", "in", "°", "'", "e", "√", "1e-30", "of"];
        for a in parts {
            for b in parts {
                for c in parts {
                    for d in ["", "2", ")", "km", "!"] {
                        answer(&format!("{a}{b}{c}{d}"));
                        answer(&format!("2{a} {b} {c}{d}"));
                    }
                }
            }
        }
    }
}

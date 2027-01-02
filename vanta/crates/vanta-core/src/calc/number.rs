//! A number that is an exact fraction while it fits, and a float after that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Number {
    /// `bottom` is above zero and shares no factor with `top`.
    Exact { top: i128, bottom: i128 },
    Near(f64),
}
use Number::{Exact, Near};

impl Number {
    /// `None` when dividing by nought.
    fn fraction(top: i128, bottom: i128) -> Option<Number> {
        let (mut a, mut b) = (top.unsigned_abs(), bottom.unsigned_abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let shared = i128::try_from(a).ok().filter(|s| *s != 0)?;
        let sign = bottom.signum();
        (sign != 0).then(|| Exact { top: top / shared * sign, bottom: bottom / shared * sign })
    }

    pub fn whole(n: i128) -> Number {
        Exact { top: n, bottom: 1 }
    }

    pub fn near(x: f64) -> Option<Number> {
        x.is_finite().then_some(Near(x))
    }

    /// `12.5e3`, with a point and no other marks.
    pub fn parse(text: &str) -> Option<Number> {
        let exact = || {
            let (digits, exponent) = text.split_once('e').unwrap_or((text, "0"));
            let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
            let top: i128 = format!("{whole}{part}").parse().ok()?;
            let power = exponent.parse::<i32>().ok()?.checked_sub(i32::try_from(part.len()).ok()?)?;
            let scale = 10i128.checked_pow(power.unsigned_abs())?;
            if power < 0 { Number::fraction(top, scale) } else { top.checked_mul(scale).map(Number::whole) }
        };
        exact().or_else(|| Number::near(text.parse().ok()?))
    }

    pub fn float(self) -> f64 {
        match self {
            Exact { top, bottom } => top as f64 / bottom as f64,
            Near(x) => x,
        }
    }

    pub fn plus(self, other: Number) -> Option<Number> {
        let exact = || match (self, other) {
            (Exact { top: a, bottom: b }, Exact { top: c, bottom: d }) => {
                Number::fraction(a.checked_mul(d)?.checked_add(c.checked_mul(b)?)?, b.checked_mul(d)?)
            }
            _ => None,
        };
        exact().or_else(|| Number::near(self.float() + other.float()))
    }

    pub fn negative(self) -> Number {
        match self {
            Exact { top, bottom } => top.checked_neg().map_or(Near(-(top as f64) / bottom as f64), |top| Exact { top, bottom }),
            Near(x) => Near(-x),
        }
    }

    pub fn minus(self, other: Number) -> Option<Number> {
        self.plus(other.negative())
    }

    pub fn times(self, other: Number) -> Option<Number> {
        let exact = || match (self, other) {
            (Exact { top: a, bottom: b }, Exact { top: c, bottom: d }) => Number::fraction(a.checked_mul(c)?, b.checked_mul(d)?),
            _ => None,
        };
        exact().or_else(|| Number::near(self.float() * other.float()))
    }

    pub fn over(self, other: Number) -> Option<Number> {
        match other {
            Exact { top, bottom } => self.times(Number::fraction(bottom, top)?),
            Near(x) => Number::near(self.float() / x),
        }
    }

    pub fn floor(self) -> Number {
        match self {
            Exact { top, bottom } => Number::whole(top.div_euclid(bottom)),
            Near(x) => Near(x.floor()),
        }
    }

    /// The remainder with the sign of `other`, as in mathematics and Python.
    pub fn modulo(self, other: Number) -> Option<Number> {
        self.minus(self.over(other)?.floor().times(other)?)
    }

    pub fn is_below_zero(self) -> bool {
        self.float() < 0.0
    }

    /// The number when it is a whole one.
    pub fn as_whole(self) -> Option<i128> {
        match self {
            Exact { top, bottom: 1 } => Some(top),
            _ => None,
        }
    }

    pub fn power(self, exponent: Number) -> Option<Number> {
        if let (Some(n), Exact { .. }) = (exponent.as_whole().filter(|n| n.abs() <= 1024), self) {
            let base = if n < 0 { Number::whole(1).over(self)? } else { self };
            let mut result = Number::whole(1);
            for _ in 0..n.abs() {
                result = result.times(base)?;
            }
            return Some(result);
        }
        if let Exact { top: 1, bottom } = exponent
            && let Some(root) = self.root(bottom)
        {
            return Some(root);
        }
        Number::near(self.float().powf(exponent.float()))
    }

    /// The root when it is exact: the fourth root of 1/16 is 1/2.
    pub fn root(self, n: i128) -> Option<Number> {
        let Exact { top, bottom } = self else { return None };
        let n = u32::try_from(n).ok().filter(|n| (2..=64).contains(n))?;
        let one = |of: i128| {
            let guess = (of as f64).powf(1.0 / f64::from(n)).round() as i128;
            guess.checked_pow(n).filter(|p| *p == of).map(|_| guess)
        };
        (top >= 0).then(|| Number::fraction(one(top)?, one(bottom)?)).flatten()
    }

    /// The number in digits, and whether that is all of it. At most 12 digits are given once some have to be cut off.
    pub fn digits(self) -> (String, bool) {
        if let Exact { top, bottom } = self
            && let Some(text) = all_digits(top, bottom)
        {
            return (text, true);
        }
        let x = self.float();
        let rounded = format!("{x:.11e}");
        let close: f64 = rounded.parse().unwrap_or(x);
        // A float that is a hair off a short number (0.49999999999999994) is that number.
        let exact = matches!(self, Near(_)) && (close - x).abs() <= x.abs() * 1e-14;
        let (digits, exponent) = rounded.split_once('e').unwrap_or((&rounded, "0"));
        let exponent: i32 = exponent.parse().unwrap_or(0);
        let text = if (-7..15).contains(&exponent) {
            trim(&format!("{close:.*}", usize::try_from(11 - exponent).unwrap_or(0)))
        } else {
            format!("{}e{exponent}", trim(digits))
        };
        (text, exact)
    }
}

/// Every digit of a fraction that ends, when there aren't too many.
fn all_digits(top: i128, bottom: i128) -> Option<String> {
    let mut scale = 1i128;
    let places = (0..=20).find(|_| {
        let ends = scale % bottom == 0;
        if !ends {
            scale = scale.saturating_mul(10);
        }
        ends
    })?;
    let digits = top.checked_mul(scale / bottom)?;
    let text = format!("{:0>width$}", digits.unsigned_abs(), width = places + 1);
    if text.len() > 24 {
        return None;
    }
    let (whole, part) = text.split_at(text.len() - places);
    let sign = if digits < 0 { "-" } else { "" };
    Some(if part.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{part}") })
}

fn trim(text: &str) -> String {
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { text };
    if text == "-0" { "0".into() } else { text.into() }
}

/// `1234567.891` as `1,234,567.891`.
pub fn grouped(text: &str) -> String {
    let end = text.find(['.', 'e']).unwrap_or(text.len());
    let start = usize::from(text.starts_with('-'));
    let mut out = text[..start].to_string();
    for (n, c) in text[start..end].chars().enumerate() {
        if n > 0 && (end - start - n).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out + &text[end..]
}

//! Reads and works out a sum.
use super::number::Number;
use std::f64::consts;

/// The result of a real sum. A number by itself isn't one, and neither are dates and phone numbers.
pub fn work_out(text: &str) -> Option<Number> {
    for mark in ['-', '/', '.'] {
        if text.matches(mark).count() > 1 && text.chars().all(|c| c.is_ascii_digit() || c == mark) {
            return None;
        }
    }
    let mut sum = Sum::new(text);
    let result = sum.whole_text()?;
    (sum.steps > 0).then_some(result)
}

/// The same, but a plain number will do.
pub fn value(text: &str) -> Option<Number> {
    Sum::new(text).whole_text()
}

struct Sum<'a> {
    rest: &'a str,
    /// How many operations were done.
    steps: u32,
    /// How many brackets and signs deep this is. Stops `((((…` from using up the stack.
    depth: u32,
    /// Inside a function's brackets a comma separates, elsewhere it can be part of a number.
    arguments: bool,
    /// In `sin(…)`, the only place where `°` can be worked out.
    angle: bool,
}

impl<'a> Sum<'a> {
    fn new(text: &'a str) -> Sum<'a> {
        Sum { rest: text, steps: 0, depth: 0, arguments: false, angle: false }
    }

    fn whole_text(&mut self) -> Option<Number> {
        let result = self.sum()?;
        self.skip();
        self.rest.is_empty().then_some(result)
    }

    fn skip(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn take(&mut self, marks: &[&str]) -> bool {
        self.skip();
        match marks.iter().find_map(|m| self.rest.strip_prefix(m)) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    /// A word, when it is one of these and doesn't go on.
    fn take_word(&mut self, words: &[&str]) -> bool {
        self.skip();
        let word = self.word();
        let found = words.iter().any(|w| w.eq_ignore_ascii_case(word));
        if found {
            self.rest = &self.rest[word.len()..];
        }
        found
    }

    fn word(&self) -> &'a str {
        let end = self.rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(self.rest.len());
        &self.rest[..end]
    }

    fn sum(&mut self) -> Option<Number> {
        let (mut total, _) = self.product()?;
        loop {
            let minus = if self.take(&["+"]) {
                false
            } else if self.take(&["-", "−", "–"]) {
                true
            } else {
                return Some(total);
            };
            let (mut part, percent) = self.product()?;
            self.steps += 1;
            // `200 + 10%` adds 10% of the 200, as a shop would.
            if percent {
                part = total.times(part)?;
            }
            total = if minus { total.minus(part)? } else { total.plus(part)? };
        }
    }

    /// Also says whether it was nothing but a percentage.
    fn product(&mut self) -> Option<(Number, bool)> {
        let (mut total, mut percent) = self.signed()?;
        loop {
            self.skip();
            let next = self.rest.chars().next();
            let (do_what, factor) = if self.take(&["*", "×", "·", "⋅"]) || self.cross() || percent && self.take_word(&["of"]) {
                (Number::times as fn(Number, Number) -> Option<Number>, self.signed()?.0)
            } else if self.take(&["/", "÷"]) {
                (Number::over as _, self.signed()?.0)
            } else if self.take_word(&["mod"]) {
                (Number::modulo as _, self.signed()?.0)
            } else if next.is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '(' | '√' | 'π')) {
                // `2(3+4)` and `2pi`. Two numbers in a row are not a sum.
                (Number::times as _, self.power()?.0)
            } else {
                return Some((total, percent));
            };
            total = do_what(total, factor)?;
            self.steps += 1;
            percent = false;
        }
    }

    /// The `x` in `3 x 4` and `1920x1080`.
    fn cross(&mut self) -> bool {
        let after = self.rest.strip_prefix(['x', 'X']).filter(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '('));
        self.rest = after.unwrap_or(self.rest);
        after.is_some()
    }

    fn signed(&mut self) -> Option<(Number, bool)> {
        self.depth += 1;
        if self.depth > 60 {
            return None;
        }
        let result = if self.take(&["-", "−"]) {
            self.signed().map(|(n, percent)| (n.negative(), percent))
        } else if self.take(&["+"]) {
            self.signed()
        } else {
            self.power()
        };
        self.depth -= 1;
        result
    }

    fn power(&mut self) -> Option<(Number, bool)> {
        let (base, percent) = self.after()?;
        if self.take(&["^", "**"]) {
            let (exponent, _) = self.signed()?;
            self.steps += 1;
            return Some((base.power(exponent)?, false));
        }
        Some((base, percent))
    }

    /// A value with what may stand behind it: `!`, `%`, `°`.
    fn after(&mut self) -> Option<(Number, bool)> {
        let mut value = self.atom()?;
        let mut percent = false;
        loop {
            if self.take(&["!"]) {
                value = factorial(value)?;
            } else if self.take(&["%"]) {
                self.skip();
                // `7 % 3` is what programmers write for the remainder.
                if self.rest.starts_with(|c: char| c.is_ascii_digit() || c == '(') {
                    value = value.modulo(self.after()?.0)?;
                } else {
                    value = value.over(Number::whole(100))?;
                    percent = true;
                    self.steps += 1;
                    continue;
                }
            } else if self.angle && (self.take(&["°"]) || self.take_word(&["deg", "degrees"])) {
                value = value.times(Number::near(consts::PI / 180.0)?)?;
            } else {
                return Some((value, percent));
            }
            percent = false;
            self.steps += 1;
        }
    }

    fn atom(&mut self) -> Option<Number> {
        self.skip();
        let first = self.rest.chars().next()?;
        if first.is_ascii_digit() || first == '.' {
            return self.number();
        }
        if self.take(&["("]) {
            return self.brackets(false).filter(|v| v.len() == 1).map(|v| v[0]);
        }
        if self.take(&["√"]) {
            return self.call("sqrt");
        }
        if self.take(&["π"]) {
            return Number::near(consts::PI);
        }
        let word = self.word();
        // `log2` and `log10` end in digits.
        let word = match self.rest[word.len()..].strip_prefix("10").map(|_| 2).or(self.rest[word.len()..].strip_prefix('2').map(|_| 1)) {
            Some(more) if word.eq_ignore_ascii_case("log") => &self.rest[..word.len() + more],
            _ => word,
        };
        self.rest = &self.rest[word.len()..];
        match word.to_ascii_lowercase().as_str() {
            "" => None,
            "pi" => Number::near(consts::PI),
            "e" => Number::near(consts::E),
            "tau" => Number::near(consts::TAU),
            name => self.call(name),
        }
    }

    /// What is between brackets, after the opening one.
    fn brackets(&mut self, arguments: bool) -> Option<Vec<Number>> {
        self.depth += 1;
        if self.depth > 60 {
            return None;
        }
        let outside = std::mem::replace(&mut self.arguments, arguments);
        let mut values = vec![self.sum()?];
        while arguments && self.take(&[",", ";"]) {
            values.push(self.sum()?);
        }
        self.arguments = outside;
        self.depth -= 1;
        self.take(&[")"]).then_some(values)
    }

    fn call(&mut self, name: &str) -> Option<Number> {
        let outside = std::mem::replace(&mut self.angle, matches!(name, "sin" | "cos" | "tan"));
        self.depth += 1;
        if self.depth > 60 {
            return None;
        }
        // `sqrt 9 + 1` is the root of 9, plus 1.
        let values = if self.take(&["("]) { self.brackets(true)? } else { vec![self.power()?.0] };
        self.depth -= 1;
        self.angle = outside;
        self.steps += 1;
        let x = values[0];
        let most = |bigger: bool| values.iter().copied().reduce(|a, b| if (b.float() > a.float()) == bigger { b } else { a });
        match name {
            "max" => return most(true),
            "min" => return most(false),
            _ if values.len() != 1 => return None,
            _ => {}
        }
        let half = Number::whole(1).over(Number::whole(2))?;
        // Sines of whole turns come out as 1e-16 instead of nought.
        let clean = |x: f64| Number::near(if x.abs() < 1e-15 { 0.0 } else { x });
        match name {
            "sqrt" => x.root(2).or_else(|| Number::near(x.float().sqrt())),
            "cbrt" => x.root(3).or_else(|| Number::near(x.float().cbrt())),
            "abs" => Some(if x.is_below_zero() { x.negative() } else { x }),
            "floor" => Some(x.floor()),
            "ceil" => Some(x.negative().floor().negative()),
            // Away from nought, as at school: -2.5 becomes -3.
            "round" if x.is_below_zero() => Some(x.negative().plus(half)?.floor().negative()),
            "round" => Some(x.plus(half)?.floor()),
            "sin" => clean(x.float().sin()),
            "cos" => clean(x.float().cos()),
            "tan" if x.float().cos().abs() < 1e-15 => None,
            "tan" => clean(x.float().tan()),
            "asin" => Number::near(x.float().asin()),
            "acos" => Number::near(x.float().acos()),
            "atan" => Number::near(x.float().atan()),
            "ln" => Number::near(x.float().ln()),
            "log" | "log10" | "lg" => Number::near(x.float().log10()),
            "log2" => Number::near(x.float().log2()),
            "exp" => Number::near(x.float().exp()),
            _ => None,
        }
    }

    /// `1234.5`, `1,234.5`, `3,5`, `1e-3`.
    fn number(&mut self) -> Option<Number> {
        let bytes = self.rest.as_bytes();
        let digits = |from: usize| bytes[from.min(bytes.len())..].iter().take_while(|b| b.is_ascii_digit()).count();
        let mut text = String::new();
        let mut at = digits(0);
        text.push_str(&self.rest[..at]);
        // `0x80070005` is a code, not nought times something.
        if text == "0" && matches!(bytes.get(1), Some(b'x' | b'X')) {
            return None;
        }
        let mut point = false;
        if !self.arguments && bytes.get(at) == Some(&b',') {
            if (1..=3).contains(&at) && digits(at + 1) == 3 {
                while bytes.get(at) == Some(&b',') && digits(at + 1) == 3 {
                    text.push_str(&self.rest[at + 1..at + 4]);
                    at += 4;
                }
            } else if at > 0 && digits(at + 1) > 0 {
                point = true;
            }
        }
        if point || bytes.get(at) == Some(&b'.') {
            let more = digits(at + 1);
            if at == 0 && more == 0 {
                return None;
            }
            text.push('.');
            text.push_str(&self.rest[at + 1..at + 1 + more]);
            at += 1 + more;
        }
        if matches!(bytes.get(at), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(bytes.get(at + 1), Some(b'-' | b'+')));
            let more = digits(at + 1 + sign);
            if more > 0 {
                text.push('e');
                text.push_str(&self.rest[at + 1..at + 1 + sign + more]);
                at += 1 + sign + more;
            }
        }
        self.rest = &self.rest[at..];
        Number::parse(&text)
    }
}

fn factorial(n: Number) -> Option<Number> {
    let n = n.as_whole().filter(|n| (0..=170).contains(n))?;
    (1..=n).try_fold(Number::whole(1), |product, k| product.times(Number::whole(k)))
}

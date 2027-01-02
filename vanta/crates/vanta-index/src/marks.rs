//! Turns the handbooks' source (Markdown, reStructuredText, AsciiDoc) into the plain text the index wants: a paragraph on a
//! line, a heading behind `# `.
use regex::{Captures, Regex};
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Form {
    Md,
    Rst,
    Adoc,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    /// The first heading of the highest rank. Empty when there is none.
    pub title: String,
    pub text: String,
    /// What stands above a Markdown page between `---`, as `name: value`; a list is joined with commas.
    pub head: HashMap<String, String>,
}

/// Lines of code kept of each example: enough to know it by, not to fill the text with.
const CODE_LINES: usize = 5;

macro_rules! rule {
    ($name:ident, $rule:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($rule).expect("a rule of our own"));
    };
}

pub fn read(form: Form, source: &str) -> Page {
    let source = source.replace("\r\n", "\n");
    match form {
        Form::Md => markdown(&source),
        Form::Rst => restructured(&source),
        Form::Adoc => asciidoc(&source),
    }
}

/// Collects lines into paragraphs and drops headings with nothing below them.
struct Lines {
    /// Takes the marks out of a whole paragraph: a link may go over two lines.
    words: fn(&str) -> String,
    title: String,
    out: Vec<String>,
    open: String,
}

impl Lines {
    fn new(words: fn(&str) -> String) -> Lines {
        Lines { words, title: String::new(), out: vec![], open: String::new() }
    }

    /// Goes on with the paragraph.
    fn more(&mut self, text: &str) {
        let text = text.trim();
        if !text.is_empty() {
            if !self.open.is_empty() {
                self.open.push(' ');
            }
            self.open.push_str(text);
        }
    }

    fn end(&mut self) {
        let open = (self.words)(&std::mem::take(&mut self.open));
        self.push(&open);
    }

    fn push(&mut self, text: &str) {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.chars().any(char::is_alphanumeric) {
            // A `#` at the start would turn a sentence into a heading.
            self.out.push(text.trim_start_matches('#').trim_start().to_string());
        }
    }

    /// A line that stands for itself and has no marks any more.
    fn line(&mut self, text: &str) {
        self.end();
        self.push(text);
    }

    fn head(&mut self, text: &str) {
        self.end();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            return;
        }
        if self.title.is_empty() && self.out.is_empty() {
            self.title = text;
            return;
        }
        self.drop_empty_head();
        self.out.push(format!("# {text}"));
    }

    fn drop_empty_head(&mut self) {
        if self.out.last().is_some_and(|l| l.starts_with("# ")) {
            self.out.pop();
        }
    }

    fn page(mut self, head: HashMap<String, String>) -> Page {
        self.end();
        self.drop_empty_head();
        Page { title: self.title, text: self.out.join("\n"), head }
    }
}

/// The simple part of YAML that handbooks use: `name: value`, values on further lines, lists.
fn front(source: &str) -> (HashMap<String, String>, &str) {
    let Some((head, rest)) = source.strip_prefix("---\n").and_then(|s| s.split_once("\n---")) else { return (HashMap::new(), source) };
    let mut all: HashMap<String, String> = HashMap::new();
    let mut last = String::new();
    for line in head.lines() {
        match line.split_once(':').filter(|(name, _)| !name.starts_with([' ', '-', '#']) && !name.is_empty()) {
            Some((name, value)) => {
                last = name.trim().to_lowercase();
                all.insert(last.clone(), unquoted(value).to_string());
            }
            None => {
                let (value, list) = line.trim().strip_prefix("- ").map_or((line.trim(), false), |v| (v, true));
                if let Some(all) = all.get_mut(&last).filter(|_| !value.is_empty()) {
                    if !all.is_empty() {
                        all.push_str(if list { ", " } else { " " });
                    }
                    all.push_str(unquoted(value));
                }
            }
        }
    }
    (all, rest.split_once('\n').map_or("", |r| r.1))
}

fn unquoted(value: &str) -> &str {
    let value = value.trim();
    let bare = |q: char| value.strip_prefix(q).and_then(|v| v.strip_suffix(q));
    bare('"').or_else(|| bare('\'')).unwrap_or(if matches!(value, ">" | ">-" | "|" | "|-") { "" } else { value })
}

rule!(MD_COMMENT, r"(?s)<!--.*?-->|\{/\*.*?\*/\}");
rule!(MD_HEAD, r"^ {0,3}(#{1,6})\s+(.*?)\s*#*\s*$");
rule!(MD_HEAD_ID, r"\s*\{#[^}]*\}\s*$");
rule!(MD_FENCE, r"^\s*(?:>\s*)?(`{3,}|~{3,})\s*(.*)$");
rule!(MD_MACRO, r#"\{\{-?\s*([A-Za-z_]+)\s*\(([^{}]*)\)\s*\}\}|\{\{[^{}]*\}\}"#);
rule!(MD_QUOTED, r#""([^"]*)"|'([^']*)'"#);
rule!(MD_SHORT, r#"\{\{[<%]\s*([^{}]*?)\s*/?[>%]\}\}"#);
rule!(MD_SHORT_TEXT, r#"\btext="([^"]*)""#);
rule!(MD_INCLUDE, r"(?i)\[!(?:INCLUDE|VIDEO|CODE)[^\]]*(?:\[[^\]]*\])?[^\]]*\](?:\([^)]*\))?");
rule!(MD_MARK, r"^\s*(?:>\s*)*(?:\[!\w+\]\s*)?");
rule!(MD_IMAGE, r"!\[[^\]]*\](?:\([^)]*\)|\[[^\]]*\])");
rule!(MD_LINK, r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\](?:\([^()]*(?:\([^()]*\)[^()]*)*\)|\[[^\]]*\])");
rule!(MD_LINK_TARGET, r"^\s*\[[^\]]+\]:\s*\S+");
rule!(MD_BULLET, r"^\s*(?:[-*+]|\d{1,3}[.)])\s+(?:\[[ xX]\]\s+)?");
rule!(MD_RULER, r"^\s*(?:[-*_=]\s*){3,}$|^\s*\|?[\s:|-]+\|[\s:|-]*$");
rule!(MD_TAG, r"</?[A-Za-z][^<>]*>");
rule!(MD_ANGLE, r"<((?:https?://|mailto:)[^<>\s]+)>");
rule!(MD_ESCAPE, r"\\([^A-Za-z0-9\s])");
rule!(MD_WEAK, r"(^|[\s(\[“])[*_]([^*_\s](?:[^*_]*[^*_\s])?)[*_]([\s).,;:!?\]”]|$)");

/// What a macro of MDN says to a reader: the shown name, or nothing. Inside backticks it isn't
/// one but tldr's way to write what one has to fill in.
fn macro_text(found: &Captures, line: &str) -> String {
    let all = found.get(0).map_or(0..0, |m| m.range());
    if line[..all.start].matches('`').count() % 2 == 1 {
        return line[all].trim_matches(['{', '}']).trim().to_string();
    }
    let Some(name) = found.get(1) else { return String::new() };
    let name = name.as_str().to_lowercase();
    if !(name.contains("ref") || name.contains("glossary") || name.starts_with("http") || name.starts_with("svg") || name.contains("element") || matches!(name.as_str(), "csp" | "rfc")) {
        return String::new();
    }
    let parts: Vec<&str> = MD_QUOTED.captures_iter(&found[2]).filter_map(|q| q.get(1).or(q.get(2))).map(|q| q.as_str()).collect();
    let shown = parts.get(1).filter(|p| !p.is_empty()).or(parts.first()).copied().unwrap_or_default();
    // `Web/API/Element/innerHTML` is shown by its end.
    shown.rsplit('/').next().unwrap_or(shown).to_string()
}

fn md_words(line: &str) -> String {
    let line = MD_MACRO.replace_all(line, |found: &Captures| macro_text(found, line));
    let line = MD_INCLUDE.replace_all(&line, "");
    let line = MD_IMAGE.replace_all(&line, "");
    // Twice, for a link around something with its own brackets.
    let line = MD_LINK.replace_all(&line, "$1");
    let line = MD_LINK.replace_all(&line, "$1");
    let line = MD_ANGLE.replace_all(&line, "$1");
    // What stands between backticks is code, and there `<`, `*` and `_` mean themselves.
    let mut out = String::new();
    for (n, part) in line.split('`').enumerate() {
        if n % 2 == 1 {
            out.push_str(part);
            continue;
        }
        let part = MD_TAG.replace_all(part, "");
        let part = part.replace("**", "").replace("__", "");
        let part = MD_WEAK.replace_all(&part, "$1$2$3");
        out.push_str(&MD_ESCAPE.replace_all(&part, "$1"));
    }
    entities(&out)
}

/// The few that are common in text, and numbers.
pub fn entities(text: &str) -> String {
    rule!(ENTITY, r"&(#\d{1,7}|#[xX][0-9a-fA-F]{1,6}|[A-Za-z]{2,8});");
    if !text.contains('&') {
        return text.to_string();
    }
    ENTITY
        .replace_all(text, |found: &Captures| {
            let name = &found[1];
            let number = match name.strip_prefix('#') {
                Some(n) => n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |hex| u32::from_str_radix(hex, 16).ok()),
                None => None,
            };
            let letter = match name {
                "amp" => "&",
                "lt" => "<",
                "gt" => ">",
                "quot" => "\"",
                "apos" | "lsquo" | "rsquo" => "’",
                "nbsp" | "ensp" | "emsp" | "thinsp" => " ",
                "ndash" => "–",
                "mdash" => "—",
                "hellip" => "…",
                "ldquo" => "“",
                "rdquo" => "”",
                "laquo" => "«",
                "raquo" => "»",
                "copy" => "©",
                "reg" => "®",
                "trade" => "™",
                "middot" => "·",
                "bull" => "•",
                "times" => "×",
                "rlm" | "lrm" | "zwnj" | "shy" => "",
                _ => return number.and_then(char::from_u32).map_or_else(|| found[0].to_string(), |c| if c.is_control() { " ".into() } else { c.to_string() }),
            };
            letter.to_string()
        })
        .into_owned()
}

fn markdown(source: &str) -> Page {
    let (head, body) = front(source);
    let body = MD_COMMENT.replace_all(body, "");
    let body = MD_SHORT.replace_all(&body, |found: &Captures| MD_SHORT_TEXT.captures(&found[1]).map_or_else(String::new, |t| t[1].to_string()));
    let mut lines = Lines::new(md_words);
    // The fence that is open, whether its code is shown, and how many lines of it there were.
    let mut fence: Option<(String, bool, usize)> = None;
    for line in body.lines() {
        if let Some((mark, shown, had)) = &mut fence {
            let bare = line.trim().trim_start_matches('>').trim();
            if bare.len() >= mark.len() && bare.chars().all(|c| mark.starts_with(c)) {
                fence = None;
            } else if *shown && *had < CODE_LINES && !bare.is_empty() {
                *had += 1;
                lines.line(bare);
            }
            continue;
        }
        if let Some(found) = MD_FENCE.captures(line) {
            lines.end();
            // MDN's examples that only a page can play say nothing as text.
            fence = Some((found[1].to_string(), !found[2].contains("interactive-example") && !found[2].contains("live-sample"), 0));
            continue;
        }
        if let Some(found) = MD_HEAD.captures(line) {
            lines.head(&md_words(&MD_HEAD_ID.replace(&found[2], "")));
            continue;
        }
        // `Title` over a line of `===`.
        if !lines.open.is_empty() && line.len() >= 3 && (line.trim_end().bytes().all(|b| b == b'=')) {
            let text = md_words(&std::mem::take(&mut lines.open));
            lines.head(&text);
            continue;
        }
        if line.trim().is_empty() || MD_RULER.is_match(line) || MD_LINK_TARGET.is_match(line) || line.trim_start().starts_with(":::") {
            lines.end();
            continue;
        }
        let mark = MD_MARK.find(line).map_or(0, |m| m.end());
        let (line, new) = match MD_BULLET.find(&line[mark..]) {
            Some(bullet) => (&line[mark + bullet.end()..], true),
            None => (&line[mark..], mark > 0 && lines.open.is_empty()),
        };
        if new {
            lines.end();
        }
        if line.trim_start().starts_with('|') {
            let cells: Vec<String> = line.trim().trim_matches('|').split('|').map(|c| md_words(c).trim().to_string()).filter(|c| !c.is_empty()).collect();
            lines.line(&cells.join(" – "));
        } else {
            lines.more(line);
        }
    }
    lines.page(head)
}

rule!(RST_DIRECTIVE, r"^(\s*)\.\.\s+([\w:+-]+?)::\s*(.*)$");
rule!(RST_OTHER, r"^(\s*)\.\.(?:\s|$)");
rule!(RST_OPTION, r"^\s+:[\w -]+:(?:\s|$)");
rule!(RST_ROLE, r":[\w:+-]+:`([^`]*)`");
rule!(RST_TARGET, r"^(.*?)\s*<[^<>]*>$");
rule!(RST_LINK, r"`([^`]*?)\s*(?:<[^<>`]*>)?`__?");
rule!(RST_BULLET, r"^\s*(?:[-*•]|\d{1,3}[.)]|#\.)\s+");

/// A line under (or over) a heading: one sign again and again.
fn underline(line: &str, least: usize) -> bool {
    let line = line.trim_end();
    line.len() >= least.max(3) && line.bytes().next().is_some_and(|f| b"=-~^\"'*+#`:._".contains(&f) && line.bytes().all(|b| b == f))
}

fn rst_words(line: &str) -> String {
    let line = RST_ROLE.replace_all(line, |found: &Captures| {
        let text = &found[1];
        let shown = RST_TARGET.captures(text).map(|t| t[1].to_string()).filter(|t| !t.is_empty());
        // `~a.b` is written out for a link and shown as `b`; `!` only says that there is no link.
        shown.unwrap_or_else(|| match text.strip_prefix('~') {
            Some(long) => long.rsplit('.').next().unwrap_or(long).to_string(),
            None => text.trim_start_matches('!').to_string(),
        })
    });
    let line = RST_LINK.replace_all(&line, "$1");
    let line = line.replace("``", "`").replace("**", "");
    let mut out = String::new();
    for (n, part) in line.split('`').enumerate() {
        out.push_str(&if n % 2 == 1 { part.into() } else { MD_ESCAPE.replace_all(&MD_WEAK.replace_all(part, "$1$2$3"), "$1").into_owned() });
    }
    out
}

/// What a directive holds for a reader.
enum Holds {
    /// Ordinary text, maybe with a first line behind the `::`.
    Text,
    /// A function, class, option …: its name is a heading.
    Named,
    Code,
    Nothing,
}

fn directive(name: &str) -> Holds {
    match name.rsplit(':').next().unwrap_or(name) {
        "note" | "warning" | "tip" | "important" | "seealso" | "danger" | "caution" | "hint" | "attention" | "admonition" | "versionadded" | "versionchanged" | "deprecated" => Holds::Text,
        "tabs" | "tab" | "group-tab" | "container" | "class" if !name.contains(':') && name != "class" => Holds::Text,
        "function" | "class" | "method" | "data" | "exception" | "attribute" | "classmethod" | "staticmethod" | "decorator" | "coroutinefunction" | "coroutinemethod" | "awaitablefunction"
        | "opcode" | "option" | "envvar" | "pdbcommand" | "type" | "macro" | "member" | "cmdoption" | "describe" => Holds::Named,
        "code-block" | "code" | "sourcecode" | "code-tab" | "doctest" | "testcode" => Holds::Code,
        _ => Holds::Nothing,
    }
}

fn restructured(source: &str) -> Page {
    let all: Vec<&str> = source.lines().collect();
    let indent = |line: &str| line.len() - line.trim_start().len();
    let mut lines = Lines::new(rst_words);
    let mut n = 0;
    while n < all.len() {
        let line = all[n];
        n += 1;
        if line.trim().is_empty() {
            lines.end();
            continue;
        }
        let skip_block = |mut n: usize, deep: usize| {
            while n < all.len() && (all[n].trim().is_empty() || indent(all[n]) > deep) {
                n += 1;
            }
            n
        };
        let code = |lines: &mut Lines, from: usize, deep: usize| {
            lines.end();
            let end = skip_block(from, deep);
            for line in all[from..end].iter().filter(|l| !l.trim().is_empty() && !RST_OPTION.is_match(l)).take(CODE_LINES) {
                lines.line(line);
            }
            end
        };
        if let Some(found) = RST_DIRECTIVE.captures(line) {
            lines.end();
            let deep = found[1].len();
            match directive(&found[2]) {
                Holds::Nothing => n = skip_block(n, deep),
                Holds::Code => n = code(&mut lines, n, deep),
                kind => {
                    if matches!(kind, Holds::Named) {
                        lines.head(&rst_words(&found[3]));
                    } else if !found[2].starts_with("version") && found[2] != *"deprecated" {
                        lines.more(&found[3]);
                    } else if n < all.len() && indent(all[n]) > deep && !all[n].trim().is_empty() {
                        // `.. versionadded:: 3.3` and below it what changed.
                        lines.more(&format!("{} {}:", if &found[2] == "versionchanged" { "Changed in" } else { "Since" }, &found[3]));
                    }
                    while n < all.len() && RST_OPTION.is_match(all[n]) {
                        n += 1;
                    }
                }
            }
            continue;
        }
        // A comment or a place for links. What is indented below belongs to it.
        if let Some(found) = RST_OTHER.captures(line) {
            n = skip_block(n, found[1].len());
            continue;
        }
        if underline(line, 3) && indent(line) == 0 {
            // A line over a heading, or one between paragraphs.
            continue;
        }
        if n < all.len() && indent(line) == 0 && underline(all[n], line.trim_end().chars().count().saturating_sub(1)) {
            lines.head(&rst_words(line).replace(" --- ", " – "));
            n += 1;
            continue;
        }
        // Tables of `+---+` and `====  ====`.
        if line.trim().bytes().all(|b| b"+-=| ".contains(&b)) {
            lines.end();
            continue;
        }
        if line.trim_start().starts_with("| ") {
            let cells: Vec<String> = line.trim().trim_matches('|').split('|').map(|c| rst_words(c).trim().to_string()).filter(|c| !c.is_empty()).collect();
            lines.line(&cells.join(" – "));
            continue;
        }
        let text = match RST_BULLET.find(line) {
            Some(bullet) => {
                lines.end();
                &line[bullet.end()..]
            }
            None => line,
        };
        match text.trim_end().strip_suffix("::") {
            Some(text) => {
                lines.more(&(text.to_string() + if text.trim().is_empty() { "" } else { ":" }));
                // Code follows, deeper than this line.
                n = code(&mut lines, n, indent(line));
            }
            None => lines.more(text),
        }
    }
    lines.page(HashMap::new())
}

rule!(ADOC_LINK, r"(?:linkgit|link|https?)?:?[\w./:-]*:([\w.+-]+)\[\d?\]|(?:link:|https?://)[^\s\[]+\[([^\]]+)\]|<<[^,>]+,([^>]+)>>|<<([^>]+)>>");
rule!(ADOC_DIRECTIVE, r"^(?:ifdef|ifndef|ifeval|endif|include|image|video|toc)::\S*\[.*\]\s*$|^:[\w!-]+:|^\[[^\]]*\]\s*$|^//(?:[^/]|$)|^\[\[.*\]\]$");
rule!(ADOC_BULLET, r"^\s*(?:[*-]{1,3}|\.{1,3}|\d{1,2}\.)\s+");
rule!(ADOC_ATTRIBUTE, r"\{([a-z-]+)\}");

fn adoc_words(line: &str) -> String {
    let line = ADOC_LINK.replace_all(line, |found: &Captures| (1..=4).find_map(|n| found.get(n)).map_or_else(String::new, |m| m.as_str().to_string()));
    let line = ADOC_ATTRIBUTE.replace_all(&line, |found: &Captures| match &found[1] {
        "litdd" => "--".to_string(),
        "empty" | "sp" | "nbsp" => " ".to_string(),
        "plus" => "+".to_string(),
        "caret" => "^".to_string(),
        "tilde" => "~".to_string(),
        "asterisk" => "*".to_string(),
        "startsb" => "[".to_string(),
        "endsb" => "]".to_string(),
        _ => found[0].to_string(),
    });
    let line = MD_WEAK.replace_all(&line, "$1$2$3");
    rule!(QUOTED, r"(^|[\s(\[])'([^'\s][^']*)'");
    QUOTED.replace_all(&line, "$1$2").replace('`', "").replace("**", "")
}

fn asciidoc(source: &str) -> Page {
    let all: Vec<&str> = source.lines().collect();
    let mut lines = Lines::new(adoc_words);
    // The line that ends the open block, and how many lines of it there were.
    let mut block: Option<(&str, usize)> = None;
    for (n, line) in all.iter().enumerate() {
        let bare = line.trim_end();
        if let Some((end, had)) = &mut block {
            if bare == *end {
                block = None;
            } else if *had < CODE_LINES && !end.starts_with('/') && !bare.trim().is_empty() {
                *had += 1;
                lines.line(bare);
            }
            continue;
        }
        let length = |line: &str| line.trim_end().chars().count();
        if n > 0 && !lines.open.is_empty() && underline(bare, 3) && length(bare).abs_diff(length(all[n - 1])) <= 2 {
            let text = adoc_words(all[n - 1].trim());
            lines.open.clear();
            lines.head(text.trim_end_matches("(1)").trim_end_matches("(5)").trim_end_matches("(7)"));
            continue;
        }
        if bare.len() >= 4 && matches!(bare.as_bytes()[0], b'-' | b'.' | b'/' | b'+') && bare.bytes().all(|b| b == bare.as_bytes()[0]) {
            lines.end();
            block = Some((bare, 0));
            continue;
        }
        if bare.is_empty() || matches!(bare, "+" | "--" | "====" | "****" | "____") || ADOC_DIRECTIVE.is_match(bare) {
            lines.end();
            continue;
        }
        if let Some(text) = bare.strip_prefix('=').filter(|_| bare.trim_start_matches('=').starts_with(' ')) {
            lines.head(&adoc_words(text.trim_start_matches('=')));
            continue;
        }
        let text = match ADOC_BULLET.find(bare) {
            Some(bullet) => {
                lines.end();
                &bare[bullet.end()..]
            }
            None => bare,
        };
        match text.strip_suffix("::").or_else(|| text.strip_suffix(";;")) {
            // An option, and its meaning below.
            Some(text) => {
                lines.end();
                lines.more(&format!("{text}:"));
            }
            None => lines.more(text),
        }
    }
    lines.page(HashMap::new())
}

/// At most about `letters` of a text, chosen so that a long page can still be found by all of it: its beginning, and of each
/// part the heading with the sentences right below.
pub fn shorten(text: &str, letters: usize) -> String {
    let count = |t: &str| t.chars().count();
    if count(text) <= letters {
        return text.to_string();
    }
    let mut parts: Vec<Vec<&str>> = vec![vec![]];
    for line in text.lines() {
        if line.starts_with("# ") {
            parts.push(vec![]);
        }
        if let Some(part) = parts.last_mut() {
            part.push(line);
        }
    }
    let heads: usize = parts[1..].iter().filter_map(|p| p.first()).map(|h| count(h)).sum();
    // The beginning says what the page is about, so it may have a third. The rest is shared out evenly, and what a short part
    // leaves goes to the next ones.
    let first = if parts.len() == 1 { letters } else { letters / 3 };
    let mut out = String::new();
    let mut left = letters;
    for (n, part) in parts.iter().enumerate() {
        let share = if n == 0 { first } else { (left.saturating_sub(heads / 2) / (parts.len() - n)).max(60) };
        let mut used = 0;
        for line in part {
            if left == 0 || used >= share && !line.starts_with("# ") {
                break;
            }
            let room = if line.starts_with("# ") { left } else { (share - used).min(left) };
            let kept = sentence(line, room);
            if !kept.is_empty() {
                out.push_str(kept);
                out.push('\n');
            }
            used += count(kept);
            left = left.saturating_sub(count(kept) + 1);
            if kept.len() < line.len() {
                break;
            }
        }
    }
    out.trim_end().to_string()
}

/// The beginning of a line, at most `most` letters, up to the end of a sentence unless that loses two thirds, else of a word.
pub fn sentence(line: &str, most: usize) -> &str {
    let Some((end, _)) = line.char_indices().nth(most) else { return line };
    let line = &line[..end];
    let stop = line.char_indices().rev().find(|(n, c)| matches!(c, '.' | '!' | '?' | '؟' | '。') && line[n + c.len_utf8()..].starts_with([' ', '\u{a0}']));
    match stop.filter(|(n, _)| n * 3 > end) {
        Some((n, c)) => &line[..n + c.len_utf8()],
        None => line.rfind(' ').map_or("", |n| &line[..n]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_becomes_plain_lines() {
        let page = read(
            Form::Md,
            "---\ntitle: \"`x` property\"\nslug: Web/X\naliases:\n  - dir\n  - 'ls'\ndescription: One\n  and two\n---\n\n<!-- no -->\n\
             The [CSS](/en-US/docs/Web/CSS) **`x`** sets {{cssxref(\"align-self\")}} on the {{domxref(\"A.b\", \"b()\")}} of a\n{{glossary(\"cross axis\")}}. {{Compat}} See [the\nlong one][x] and `tar {{path/to/x}}`.\n\n\
             ```css interactive-example\nno: no;\n```\n\n## What is *it*? {#id}\n\n> [!NOTE]\n> Use `a < b` and `*c*` &amp; more.\n\n- one\n- [two](x_(y))\n\n\
             | 0x1 | The [disk](d) is _full_ |\n|-----|------|\n\n```js\na();\n\nb();\nc\nd\ne\nf\n```\n## Empty\n\n## See also\n![x](y)\n",
        );
        assert_eq!(page.head["title"], "`x` property");
        assert_eq!(page.head["slug"], "Web/X");
        assert_eq!(page.head["aliases"], "dir, ls");
        assert_eq!(page.head["description"], "One and two");
        assert_eq!(
            page.text,
            "The CSS x sets align-self on the b() of a cross axis. See the long one and tar path/to/x.\n# What is it?\nUse a < b and *c* & more.\none\ntwo\n0x1 – The disk is full\na();\nb();\nc\nd\ne"
        );
    }

    #[test]
    fn markdown_takes_its_title_from_the_first_heading_and_hugo_words_from_text() {
        let page = read(Form::Md, "# Title\n\nA {{< tip text=\"container\" id=\"x\" >}} in {{< x >}}**FORMAT\\_MESSAGE** here.\n{{% note %}}\nNo snake_case_name harmed.\n{{% /note %}}\n");
        assert_eq!((page.title.as_str(), page.text.as_str()), ("Title", "A container in FORMAT_MESSAGE here.\nNo snake_case_name harmed."));
    }

    #[test]
    fn restructured_text_becomes_plain_lines() {
        let page = read(
            Form::Rst,
            ":mod:`!shutil` --- High-level file operations\n=============================================\n\n.. module:: shutil\n   :synopsis: No.\n\n\
             The :mod:`!shutil` module, see :func:`~os.copy` and\n`the page <https://x.y>`_ or ``a_b``.\n\n.. _here:\n\n.. function:: copy(src, dst, *, follow=True)\n\n   Copies a *file*. For example::\n\n      copy(a, b)\n\n\
             \x20  .. versionadded:: 3.3\n\n   .. versionchanged:: 3.8\n      It is faster.\n\n.. image:: x.png\n   :alt: no\n\n.. warning::\n\n   It is :ref:`slow <x>`.\n",
        );
        assert_eq!(page.title, "shutil – High-level file operations");
        assert_eq!(
            page.text,
            "The shutil module, see copy and the page or a_b.\n# copy(src, dst, *, follow=True)\nCopies a file. For example:\ncopy(a, b)\nChanged in 3.8: It is faster.\nIt is slow."
        );
    }

    #[test]
    fn asciidoc_becomes_plain_lines() {
        let page = read(
            Form::Adoc,
            "git-rebase(1)\n=============\n\nNAME\n----\ngit-rebase - Reapply commits\n\nSYNOPSIS\n--------\n[verse]\n'git rebase' [-i]\n\nDESCRIPTION\n-----------\nSee linkgit:git-log[1] and <<X,the mode>>.\n\n\
             ------------\n  A---B topic\n------------\n\n--onto <newbase>::\n\tWhere to go.\n+\nMore `here`.\n\ninclude::x.adoc[]\n",
        );
        assert_eq!(page.title, "git-rebase");
        assert_eq!(
            page.text,
            "# NAME\ngit-rebase - Reapply commits\n# SYNOPSIS\ngit rebase [-i]\n# DESCRIPTION\nSee git-log and the mode.\nA---B topic\n--onto <newbase>: Where to go.\nMore here."
        );
    }

    #[test]
    fn a_long_page_keeps_every_heading_and_the_sentence_below() {
        let part = |n: usize| format!("# Part {n}\nFirst thing about {n}. {}\n", "More words follow here. ".repeat(40));
        let text = "What it is. ".repeat(100) + "\n" + &(0..20).map(part).collect::<String>();
        let short = shorten(&text, 3000);
        assert!(short.chars().count() <= 3100, "{}", short.chars().count());
        for n in 0..20 {
            assert!(short.contains(&format!("# Part {n}\nFirst thing about {n}.")), "{n}: {short}");
        }
        assert_eq!(shorten("short", 100), "short");
        assert_eq!(sentence("One two. Three four five", 15), "One two.");
        assert_eq!(sentence("One. Three four five", 18), "One. Three four");
    }
}

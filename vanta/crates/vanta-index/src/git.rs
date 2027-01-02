//! Handbooks that are kept in public git repositories. Only the files that are wanted are fetched, and only after a change.
use crate::{
    fetch::run,
    list::{Collected, Recipe, Work},
    marks::{self, Form, Page},
};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use vanta_core::api::Millis;
use vanta_search::index::Document;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Git {
    /// `owner/name` on GitHub.
    repo: String,
    /// What to fetch, as git's sparse checkout writes it.
    take: Vec<String>,
    form: Form,
    /// The beginning of a file's path, and the address it stands for. The first that fits counts.
    pages: Vec<(String, String)>,
    /// Put behind the address, like `.html`.
    ends: String,
    /// Addresses are in small letters.
    lower: bool,
    /// The name in the page's head that holds its address.
    address: String,
    /// `{}` is the page's own title, `{name}` its file's name.
    title: String,
    /// The file's name, like `E0382`, is what people search for.
    named: bool,
    /// Only paths that begin like these, if any are given, and none of `skip`.
    only: Vec<String>,
    skip: Vec<String>,
}

impl Default for Git {
    fn default() -> Git {
        let text = String::new;
        Git { repo: text(), take: vec![], form: Form::Md, pages: vec![], ends: text(), lower: false, address: text(), title: "{}".into(), named: false, only: vec![], skip: vec![] }
    }
}

/// This file and the one that reads the pages: when they change, the pages are read again.
pub const CODE: &str = concat!(include_str!("git.rs"), include_str!("marks.rs"));

/// `None` when nothing changed since `mark`.
pub fn collect(recipe: &Recipe, git: &Git, mark: &str, work: &Work) -> Result<Option<Collected>, String> {
    let address = format!("https://github.com/{}.git", git.repo);
    let newest = String::from_utf8_lossy(&run("git", &["ls-remote", &address, "HEAD"])?).split_whitespace().next().unwrap_or_default().to_string();
    if newest.is_empty() {
        return Err(format!("{} has no newest version", git.repo));
    }
    if newest == mark {
        return Ok(None);
    }
    let folder = work.folder.join("git").join(&recipe.id);
    let at = folder.to_string_lossy().into_owned();
    if !folder.join(".git").exists() {
        run("git", &["clone", "--quiet", "--depth=1", "--filter=blob:none", "--no-checkout", "--sparse", &address, &at])?;
    }
    let mut take = vec!["-C", &at, "sparse-checkout", "set", "--no-cone"];
    take.extend(git.take.iter().map(String::as_str));
    run("git", &take)?;
    // Of a folder that is there from last time only the changed files come.
    run("git", &["-C", &at, "fetch", "--quiet", "--depth=1", "--filter=blob:none", "origin", &newest])?;
    run("git", &["-C", &at, "checkout", "--quiet", "--force", "--detach", &newest])?;

    let mut files = vec![];
    walk(&folder, &mut files);
    files.sort();
    let documents: Vec<Document> = files
        .iter()
        .filter_map(|file| {
            let path = file.strip_prefix(&folder).ok()?.to_string_lossy().replace('\\', "/");
            let source = std::fs::read(file).ok().filter(|s| s.len() < 4_000_000)?;
            document(recipe, git, &path, &String::from_utf8_lossy(&source), work.now)
        })
        .collect();
    if documents.is_empty() {
        return Err(format!("{} has none of the pages that are wanted", git.repo));
    }
    Ok(Some(Collected { documents, mark: newest, left: None }))
}

fn walk(folder: &Path, into: &mut Vec<PathBuf>) {
    let Ok(all) = std::fs::read_dir(folder) else { return };
    for entry in all.flatten() {
        // A link could lead out of the folder.
        match entry.file_type() {
            Ok(t) if t.is_dir() && entry.file_name() != ".git" => walk(&entry.path(), into),
            Ok(t) if t.is_file() => into.push(entry.path()),
            _ => {}
        }
    }
}

fn document(recipe: &Recipe, git: &Git, path: &str, source: &str, now: Millis) -> Option<Document> {
    let ending = match git.form {
        Form::Md => ".md",
        Form::Rst => ".rst",
        Form::Adoc => ".adoc",
    };
    let bare = path.strip_suffix(ending)?;
    if git.skip.iter().any(|s| path.starts_with(s)) || !git.only.is_empty() && !git.only.iter().any(|s| path.starts_with(s)) {
        return None;
    }
    let Page { title, text, head } = marks::read(git.form, source);
    if head.get("draft").is_some_and(|d| d == "true") || head.contains_key("redirect_url") {
        return None;
    }
    let url = address(git, bare, &head)?;
    let name = bare.rsplit('/').next().unwrap_or(bare);
    let said = |name: &str| head.get(name).map(|t| t.replace('`', "").replace("\\_", "_")).filter(|t| !t.trim().is_empty());
    let title = said("title").or(Some(title).filter(|t| !t.is_empty())).unwrap_or_else(|| name.to_string());
    // Pages written by a program start with this. `kubeadm_certs/_index` is about `kubeadm certs`.
    let title = if title == "Synopsis" { bare.trim_end_matches("/_index").rsplit('/').next().unwrap_or(name).replace('_', " ") } else { title };
    let about = head.get("description").map(|d| d.trim()).filter(|d| !text.starts_with(*d)).unwrap_or_default();
    let text = if about.is_empty() { text } else { format!("{about}\n{text}") };
    // A page with hardly a sentence is a list of links or a stub.
    if text.chars().count() < 80 {
        return None;
    }
    let mut names: Vec<String> = head.get("aliases").filter(|a| !a.contains('/')).map_or_else(Vec::new, |a| a.split(", ").map(str::to_string).collect());
    // MDN's `align-items` of a page titled `align-items CSS property`.
    names.extend(said("short-title"));
    if git.named {
        names.push(name.to_string());
    }
    let arabic = path.contains(".ar/");
    // Further down in the tree is less often what was meant.
    let deep = url.trim_end_matches('/').matches('/').count().saturating_sub(4) as f64;
    Some(Document {
        text: marks::shorten(&text, recipe.letters),
        title: git.title.replace("{}", title.trim()).replace("{name}", name),
        names,
        url,
        language: Some(if arabic { "ar" } else { "en" }.into()),
        date: head.get("ms.date").and_then(|d| us_date(d)),
        seen: now,
        collection: recipe.id.clone(),
        site: recipe.name.clone(),
        standing: (recipe.standing - 0.02 * deep).max(0.2),
        adult: Some(false),
        ..Default::default()
    })
}

fn address(git: &Git, bare: &str, head: &std::collections::HashMap<String, String>) -> Option<String> {
    let (from, to) = git.pages.iter().find(|(from, _)| bare.starts_with(from.as_str()))?;
    if !git.address.is_empty() {
        let own = head.get(&git.address)?.trim_start_matches('/');
        return Some(format!("{to}{own}"));
    }
    let mut rest = bare[from.len()..].to_string();
    // The page of a folder.
    for index in ["_index", "index", "README"] {
        if let Some(folder) = rest.strip_suffix(index).filter(|f| f.is_empty() || f.ends_with('/')) {
            rest = folder.to_string();
            break;
        }
    }
    if git.lower {
        rest = rest.to_lowercase();
    }
    if !rest.is_empty() && !rest.ends_with('/') {
        rest.push_str(&git.ends);
    }
    Some(format!("{to}{rest}"))
}

/// `07/14/2025`, as Microsoft writes dates in the head of its pages.
fn us_date(text: &str) -> Option<Millis> {
    let day = jiff::civil::Date::strptime("%m/%d/%Y", text.trim()).ok()?;
    Some(day.to_zoned_datetime(jiff::tz::TimeZone::UTC).ok()?.timestamp().as_millisecond() as Millis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list;

    fn page(id: &str, path: &str, source: &str) -> Option<Document> {
        let recipes = list::read().unwrap();
        let recipe = recipes.iter().find(|r| r.id == id).unwrap();
        let list::From::Git(git) = &recipe.from else { panic!("{id} is no git collection") };
        document(recipe, git, path, source, 5.0)
    }

    const TEXT: &str = "It has enough words to be a page of its own, which a stub with one short line of text has not.";

    #[test]
    fn every_handbook_gives_its_pages_their_real_address() {
        let md = format!("---\ntitle: T\nslug: Web/CSS/align\npermalink: /docs/basic.html\n---\n{TEXT}\n");
        for (id, path, url) in [
            ("mdn", "files/en-us/web/css/align/index.md", "https://developer.mozilla.org/en-US/docs/Web/CSS/align"),
            ("typescript", "packages/documentation/copy/en/a/B.md", "https://www.typescriptlang.org/docs/basic.html"),
            ("react", "src/content/reference/react/useState.md", "https://react.dev/reference/react/useState"),
            ("react", "src/content/index.md", "https://react.dev/"),
            ("kubernetes", "content/en/docs/concepts/pods/_index.md", "https://kubernetes.io/docs/concepts/pods/"),
            ("kubernetes", "content/en/docs/concepts/pods/life.md", "https://kubernetes.io/docs/concepts/pods/life/"),
            ("docker", "content/manuals/engine/install/ubuntu.md", "https://docs.docker.com/engine/install/ubuntu/"),
            ("docker", "content/reference/x.md", "https://docs.docker.com/reference/x/"),
            ("powershell", "reference/7.5/Microsoft.PowerShell.Core/Get-Help.md", "https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/get-help"),
            ("rust-errors", "compiler/rustc_error_codes/src/error_codes/E0382.md", "https://doc.rust-lang.org/error_codes/E0382.html"),
            ("tldr", "pages.ar/common/tar.md", "https://github.com/tldr-pages/tldr/blob/main/pages.ar/common/tar.md"),
            ("vue", "src/guide/introduction.md", "https://vuejs.org/guide/introduction.html"),
        ] {
            assert_eq!(page(id, path, &md).unwrap().url, url);
        }
        assert_eq!(page("python", "Doc/library/os.rst", &format!("A\n===\n\n{TEXT}\n")).unwrap().url, "https://docs.python.org/3/library/os.html");
        assert_eq!(page("git", "Documentation/git-add.adoc", &format!("git-add(1)\n==========\n\n{TEXT}\n")).unwrap().title, "git-add");
        assert!(page("docker", "content/includes/x.md", &md).is_none() && page("vue", "src/partners/x.md", &md).is_none() && page("mdn", "files/x.json", &md).is_none());
    }

    #[test]
    fn a_page_keeps_its_codes_other_names_date_and_language() {
        let code = page("rust-errors", "compiler/rustc_error_codes/src/error_codes/E0382.md", TEXT).unwrap();
        assert_eq!((code.title.as_str(), code.names.as_slice(), code.language.as_deref()), ("Rust error E0382", &["E0382".to_string()][..], Some("en")));
        let written = page("kubernetes", "content/en/docs/reference/kubeadm_certs/_index.md", &format!("## Synopsis\n\n{TEXT}\n")).unwrap();
        assert!(written.title.starts_with("kubeadm certs"), "{}", written.title);
        let list = page("powershell", "reference/7.5/M/Get-ChildItem.md", &format!("---\ntitle: Get-ChildItem\naliases:\n  - dir\n  - ls\nms.date: 01/02/2026\n---\n{TEXT}")).unwrap();
        assert_eq!((list.names, list.date), (vec!["dir".to_string(), "ls".into()], Some(1_767_312_000_000.0)));
        assert_eq!(page("tldr", "pages.ar/common/tar.md", &format!("# tar\n\n{TEXT}")).unwrap().language.as_deref(), Some("ar"));
        assert!(page("mdn", "files/en-us/x/index.md", "---\nslug: X\n---\nToo short.").is_none());
    }
}

//! The Browser Tools' side of the engine: what a site may do, what is forgotten, a page's article and its film or music.
pub mod extensions;
pub mod picture;
pub mod processes;

use crate::{
    app::{app, now},
    com::{text, wide},
    exec,
    pages::Page,
    view::View,
    wait,
    window::Window,
};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};
use vanta_core::api::{Id, Millis, tools::*};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::Interface;

pub const ALL: [Tool; 8] =
    [Tool::Picture, Tool::Pdf, Tool::Permissions, Tool::Clear, Tool::Article, Tool::Media, Tool::Processes, Tool::Extensions];

/// What a site can be allowed, as the engine calls it. Pop-ups nobody clicked for are never opened, and the engine has no
/// switch for what is on the home network, so neither is on the list.
const KINDS: [(PermissionKind, COREWEBVIEW2_PERMISSION_KIND); 12] = [
    (PermissionKind::Camera, COREWEBVIEW2_PERMISSION_KIND_CAMERA),
    (PermissionKind::Microphone, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE),
    (PermissionKind::Location, COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION),
    (PermissionKind::Notifications, COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS),
    (PermissionKind::Clipboard, COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ),
    (PermissionKind::Autoplay, COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY),
    (PermissionKind::Downloads, COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS),
    (PermissionKind::Files, COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE),
    (PermissionKind::Fonts, COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS),
    (PermissionKind::Sensors, COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS),
    (PermissionKind::Midi, COREWEBVIEW2_PERMISSION_KIND_MIDI_SYSTEM_EXCLUSIVE_MESSAGES),
    (PermissionKind::Windows, COREWEBVIEW2_PERMISSION_KIND_WINDOW_MANAGEMENT),
];

thread_local! {
    /// Which question about a page's media each window asked last. An older one isn't followed any more.
    static FOLLOWED: RefCell<HashMap<Id, Id>> = RefCell::default();
}

pub fn page(tab: &str) -> Result<Rc<Page>> {
    app().page(tab).context("There is no website in that tab.")
}

/// A view with the cookies and settings of this window's pages: one that is open, or a new one that ends with this.
pub async fn view_of(window: &Window) -> Result<Rc<View>> {
    let tab = app().active_tab(&window.id).context("This window has no tab.")?;
    let profile = app().profile_of(&tab).context("This window has no tab.")?;
    if let Some(view) = app().view_with(&profile) {
        return Ok(view);
    }
    let engine = app().engine().context("The browser engine isn't running")?;
    let view = View::new(&engine, window.handle, &profile, false).await?;
    view.show(false)?;
    Ok(Rc::new(view))
}

struct Setting {
    kind: COREWEBVIEW2_PERMISSION_KIND,
    origin: String,
    state: COREWEBVIEW2_PERMISSION_STATE,
}

/// Everything a site was ever allowed or refused.
async fn settings(profile: &ICoreWebView2Profile4) -> Result<Vec<Setting>> {
    let all = wait!(GetNonDefaultPermissionSettingsCompletedHandler, |done| profile.GetNonDefaultPermissionSettings(&done))?;
    let Some(all) = all else { return Ok(vec![]) };
    let mut count = 0;
    unsafe { all.Count(&mut count)? };
    let one = |at| unsafe {
        let setting = all.GetValueAtIndex(at)?;
        let (mut kind, mut state) = Default::default();
        setting.PermissionKind(&mut kind)?;
        setting.PermissionState(&mut state)?;
        Ok(Setting { kind, origin: text(|t| setting.PermissionOrigin(t)), state })
    };
    (0..count).map(one).collect()
}

async fn allow(profile: &ICoreWebView2Profile4, kind: COREWEBVIEW2_PERMISSION_KIND, site: &str, state: COREWEBVIEW2_PERMISSION_STATE) -> Result<()> {
    let site = wide(site);
    wait!(SetPermissionStateCompletedHandler -> (), |done| profile.SetPermissionState(kind, site.ptr(), state, &done))
}

fn is_site(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// Whether an address belongs to a site like `https://example.com:8080`.
fn belongs(url: &str, origin: &str) -> bool {
    let origin = origin.trim_end_matches('/');
    !origin.is_empty() && url.strip_prefix(origin).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
}

pub async fn permissions(tab: &str) -> Result<Vec<Permission>> {
    let page = page(tab)?;
    let url = page.view.source();
    if !is_site(&url) {
        return Ok(vec![]);
    }
    let set = settings(&unsafe { page.view.core.Profile()?.cast()? }).await?;
    let state = |engine| match set.iter().find(|s| s.kind == engine && belongs(&url, &s.origin)).map(|s| s.state) {
        Some(COREWEBVIEW2_PERMISSION_STATE_ALLOW) => PermissionState::Allow,
        Some(COREWEBVIEW2_PERMISSION_STATE_DENY) => PermissionState::Block,
        _ => PermissionState::Usual,
    };
    Ok(KINDS.iter().map(|(kind, engine)| Permission { kind: *kind, state: state(*engine) }).collect())
}

pub async fn set_permission(tab: &str, kind: PermissionKind, state: PermissionState) -> Result<()> {
    let page = page(tab)?;
    let url = page.view.source();
    let engine = KINDS.iter().find(|(k, _)| *k == kind).context("The browser engine has no switch for that.")?.1;
    anyhow::ensure!(is_site(&url), "There is no website in that tab.");
    let state = match state {
        PermissionState::Usual => COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
        PermissionState::Allow => COREWEBVIEW2_PERMISSION_STATE_ALLOW,
        PermissionState::Block => COREWEBVIEW2_PERMISSION_STATE_DENY,
    };
    allow(&unsafe { page.view.core.Profile()?.cast()? }, engine, &url, state).await
}

/// Forgets what the engine kept since `from`. Permissions have no dates, so all of them go.
pub async fn clear(window: &Window, what: &[Kept], from: Millis) -> Result<()> {
    let view = view_of(window).await?;
    let profile: ICoreWebView2Profile4 = unsafe { view.core.Profile()?.cast()? };
    let kinds = what.iter().fold(0, |all, one| {
        all | match one {
            Kept::Cookies => COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE.0 | COREWEBVIEW2_BROWSING_DATA_KINDS_SERVICE_WORKERS.0,
            Kept::Cache => COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0,
            Kept::Forms => COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL.0,
            Kept::Passwords => COREWEBVIEW2_BROWSING_DATA_KINDS_PASSWORD_AUTOSAVE.0,
            Kept::Permissions => 0,
        }
    });
    if kinds != 0 {
        let kinds = COREWEBVIEW2_BROWSING_DATA_KINDS(kinds as _);
        // The engine counts in seconds.
        wait!(ClearBrowsingDataCompletedHandler -> (), |done| match from > 0.0 {
            true => profile.ClearBrowsingDataInTimeRange(kinds, from / 1000.0, now() / 1000.0 + 1.0, &done),
            false => profile.ClearBrowsingData(kinds, &done),
        })?;
    }
    if what.contains(&Kept::Permissions) {
        for setting in settings(&profile).await? {
            allow(&profile, setting.kind, &setting.origin, COREWEBVIEW2_PERMISSION_STATE_DEFAULT).await?;
        }
    }
    Ok(())
}

pub async fn article(tab: &str) -> Result<Option<Article>> {
    let said = page(tab)?.view.eval_apart(include_str!("article.js"), false).await?;
    let article: Option<Article> = serde_json::from_value(said).context("The page's article couldn't be read")?;
    Ok(article.map(|mut article| {
        // The address is the engine's word and not the page's.
        article.url = app().page(tab).map_or_else(String::new, |p| p.view.source());
        article
    }))
}

async fn look(page: &Page, act: Value) -> Result<Option<Media>> {
    let person = !act.is_null();
    let script = format!("({})({act})", include_str!("media.js").trim_end());
    // A page that sleeps or hangs gives no answer.
    let said = exec::within(Duration::from_secs(3), page.view.eval_apart(&script, person)).await.context("The page doesn't answer.")??;
    let media: Option<Media> = serde_json::from_value(said).context("The page's film or music couldn't be read")?;
    Ok(media.map(|media| Media { tab: page.tab.clone(), ..media }))
}

/// How the tab's film or music is, and follows it until this window asks again.
pub async fn media(window: &Rc<Window>, tab: Option<Id>) -> Result<Option<Media>> {
    let question = vanta_core::new_id();
    FOLLOWED.with_borrow_mut(|all| all.insert(window.id.clone(), question.clone()));
    let Some(tab) = tab else { return Ok(None) };
    let first = look(&*page(&tab)?, Value::Null).await?;
    let (inner, mut last) = (window.clone(), first.clone());
    exec::spawn(window.scope, async move {
        // shortcut: looked at once a second and only while it is asked for, listen in the page when that is seen in the figures
        loop {
            exec::sleep(Duration::from_secs(1)).await;
            if FOLLOWED.with_borrow(|all| all.get(&inner.id) != Some(&question)) {
                return;
            }
            let Some(page) = app().page(&tab) else { return };
            let Ok(now) = look(&page, Value::Null).await else { continue };
            let current = FOLLOWED.with_borrow(|all| all.get(&inner.id) == Some(&question));
            if current && now != last {
                // One that is gone is told as one without a name that doesn't play.
                inner.send("tools.media", &now.clone().unwrap_or(Media { tab: tab.clone(), ..Default::default() }));
                last = now;
            }
        }
    });
    Ok(first)
}

pub async fn media_do(tab: &str, what: MediaAct) -> Result<()> {
    let act = match what {
        MediaAct::Play => json!("play"),
        MediaAct::Pause => json!("pause"),
        MediaAct::Go(to) => json!({ "go": to }),
        MediaAct::PictureInPicture(on) => json!({ "pictureInPicture": on }),
    };
    if look(&*page(tab)?, act).await?.is_none() {
        bail!("Nothing plays on that page.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_is_its_whole_name() {
        assert!(belongs("https://a.example/b?c", "https://a.example"));
        assert!(belongs("https://a.example:8080/", "https://a.example:8080/"));
        assert!(!belongs("https://a.example.evil.example/", "https://a.example"));
        assert!(!belongs("https://a.example:8080/", "https://a.example"));
        assert!(!belongs("https://a.example/", ""));
    }
}

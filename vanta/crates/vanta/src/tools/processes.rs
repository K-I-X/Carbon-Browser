//! What VANTA is made of while it runs, and what each part uses.
use crate::{app::app, com::{flag, text}, view::Engine, wait, window};
use anyhow::{Context, Result, ensure};
use std::{cell::RefCell, collections::HashMap, time::Instant};
use vanta_core::api::{Id, tools::{Process, ProcessKind}};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    Foundation::FILETIME,
    System::{ProcessStatus::*, Threading::*},
};
use windows::core::{Interface, Owned};

thread_local! {
    /// The processor time of each when it was last asked for.
    static BEFORE: RefCell<HashMap<u32, (u64, Instant)>> = RefCell::default();
}

/// Whom a page's frame belongs to.
enum Owner {
    Tab(Id),
    Interface,
}

pub async fn all() -> Result<Vec<Process>> {
    let engine = app().engine().context("The browser engine isn't running")?;
    let environment: ICoreWebView2Environment13 = engine.environment.cast()?;
    let list = wait!(GetProcessExtendedInfosCompletedHandler, |done| environment.GetProcessExtendedInfos(&done))?;
    let list = list.context("The browser engine doesn't say what it runs")?;
    let owners = owners();
    let mut count = 0;
    unsafe { list.Count(&mut count)? };
    let mut all = vec![];
    all.extend(measured(std::process::id(), ProcessKind::Vanta, vec![]));
    for at in 0..count {
        let (mut pid, mut kind) = (0, COREWEBVIEW2_PROCESS_KIND::default());
        let process = unsafe { list.GetValueAtIndex(at)? };
        unsafe {
            let about = process.ProcessInfo()?;
            about.ProcessId(&mut pid)?;
            about.Kind(&mut kind)?;
        }
        let (mut tabs, mut interface, mut extension) = (vec![], false, false);
        if kind == COREWEBVIEW2_PROCESS_KIND_RENDERER {
            for (frame, source) in unsafe { frames(&process.AssociatedFrameInfos()?)? } {
                extension |= source.starts_with("chrome-extension:");
                match owners.get(&frame) {
                    Some(Owner::Tab(tab)) if !tabs.contains(tab) => tabs.push(tab.clone()),
                    Some(Owner::Interface) => interface = true,
                    _ => {}
                }
            }
        }
        let kind = match kind {
            COREWEBVIEW2_PROCESS_KIND_BROWSER => ProcessKind::Engine,
            COREWEBVIEW2_PROCESS_KIND_GPU => ProcessKind::Graphics,
            COREWEBVIEW2_PROCESS_KIND_RENDERER if interface => ProcessKind::Interface,
            COREWEBVIEW2_PROCESS_KIND_RENDERER if extension && tabs.is_empty() => ProcessKind::Extension,
            COREWEBVIEW2_PROCESS_KIND_RENDERER => ProcessKind::Page,
            _ => ProcessKind::Service,
        };
        all.extend(measured(pid as u32, kind, tabs));
    }
    BEFORE.with_borrow_mut(|before| before.retain(|pid, _| all.iter().any(|p| p.pid == *pid)));
    Ok(all)
}

/// The first frame of every view.
fn owners() -> HashMap<u32, Owner> {
    let frame = |core: &ICoreWebView2_22| {
        let mut id = 0;
        unsafe { core.FrameId(&mut id) }.ok().map(|()| id)
    };
    let pages = app().all_pages();
    let pages = pages.iter().filter_map(|page| Some((frame(&page.view.core)?, Owner::Tab(page.tab.clone()))));
    let windows = window::all();
    let interfaces = windows.iter().filter_map(|w| Some((frame(&w.interface.borrow().as_ref()?.core)?, Owner::Interface)));
    pages.chain(interfaces).collect()
}

/// Of each frame, the first frame of the page it is in, and its own address.
unsafe fn frames(all: &ICoreWebView2FrameInfoCollection) -> Result<Vec<(u32, String)>> {
    let mut found = vec![];
    unsafe {
        let next = all.GetIterator()?;
        while flag(|f| next.HasCurrent(f)) {
            let frame = next.GetCurrent()?;
            let source = text(|t| frame.Source(t));
            let mut top: ICoreWebView2FrameInfo2 = frame.cast()?;
            while let Ok(parent) = top.ParentFrameInfo() {
                top = parent.cast()?;
            }
            let mut id = 0;
            top.FrameId(&mut id)?;
            found.push((id, source));
            let mut more = Default::default();
            next.MoveNext(&mut more)?;
        }
    }
    Ok(found)
}

/// `None` when it ended meanwhile.
fn measured(pid: u32, kind: ProcessKind, tabs: Vec<Id>) -> Option<Process> {
    let (memory, time) = unsafe {
        let process = Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
        let mut memory = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
        let own = match GetProcessMemoryInfo(*process, (&raw mut memory).cast(), memory.cb) {
            Ok(()) => memory.PrivateWorkingSetSize,
            // Windows 10 before 22H2 doesn't know that figure; the nearest it has counts what is on the disk too.
            Err(_) => {
                GetProcessMemoryInfo(*process, (&raw mut memory).cast(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32).ok()?;
                memory.PrivateUsage
            }
        };
        let (mut start, mut end, mut kernel, mut user) = <(FILETIME, FILETIME, FILETIME, FILETIME)>::default();
        GetProcessTimes(*process, &mut start, &mut end, &mut kernel, &mut user).ok()?;
        let ticks = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
        (own as f64, ticks(kernel) + ticks(user))
    };
    let now = Instant::now();
    let before = BEFORE.with_borrow_mut(|all| all.insert(pid, (time, now)));
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let cpu = before.and_then(|(then, at)| percent(time.saturating_sub(then), now.duration_since(at).as_secs_f64(), cores));
    let can_end = !matches!(kind, ProcessKind::Vanta | ProcessKind::Interface | ProcessKind::Engine);
    Some(Process { pid, kind, tabs, memory, cpu, can_end })
}

/// Of the whole computer, from processor time in Windows' steps of 100 ns.
fn percent(ticks: u64, seconds: f64, cores: usize) -> Option<f64> {
    // Too short a time gives no honest figure.
    (seconds > 0.1).then(|| (ticks as f64 / 1e7 / seconds / cores as f64 * 100.0).min(100.0))
}

pub async fn end(pid: u32) -> Result<()> {
    // Only what is on the list now: the number may be another program's by now.
    let known = all().await?.into_iter().any(|p| p.pid == pid && p.can_end);
    ensure!(known, "That part has ended already, or VANTA can't do without it.");
    unsafe {
        let process = Owned::new(OpenProcess(PROCESS_TERMINATE, false, pid).context("Windows doesn't let VANTA end it")?);
        Ok(TerminateProcess(*process, 1)?)
    }
}

#[cfg(feature = "qa")]
impl Engine {
    /// The engine's processes: their ids, and what kind each is (0 is the one that runs the others).
    pub fn processes(&self) -> Vec<(i32, i32)> {
        unsafe {
            let Ok(all) = self.environment.GetProcessInfos() else { return vec![] };
            let mut count = 0;
            _ = all.Count(&mut count);
            let one = |at| {
                let info = all.GetValueAtIndex(at).ok()?;
                let (mut id, mut kind) = (0, COREWEBVIEW2_PROCESS_KIND::default());
                info.ProcessId(&mut id).ok()?;
                info.Kind(&mut kind).ok()?;
                Some((id, kind.0))
            };
            (0..count).filter_map(one).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_core_that_is_busy_is_a_part_of_the_computer() {
        assert_eq!(percent(10_000_000, 1.0, 4), Some(25.0));
        assert_eq!(percent(0, 1.0, 4), Some(0.0));
        assert_eq!(percent(10_000_000, 0.01, 4), None);
    }
}

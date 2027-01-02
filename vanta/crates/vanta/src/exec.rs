//! Futures on the window thread. Every wake is a message to one hidden window, so tasks also run inside the loops Windows
//! starts by itself (menus, file dialogs, moving and resizing a window).
use anyhow::{Result, anyhow};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll, Wake, Waker},
    time::Duration,
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::WindowsAndMessaging::*,
};
use windows::core::PCWSTR;

const WM_WAKE: u32 = WM_APP;

/// What owns a task. When a window closes its scope ends, and nothing of it runs again.
pub type Scope = u64;
/// Tasks of the program itself.
pub const PROGRAM: Scope = 0;

type Work = Pin<Box<dyn Future<Output = ()>>>;

struct Task {
    scope: Scope,
    /// Missing while it runs: a nested loop must not run it a second time.
    work: Option<Work>,
    /// It was woken by a message while it ran.
    again: bool,
    waker: Arc<Alarm>,
}

struct Alarm {
    window: isize,
    task: u64,
    /// A message for it is already waiting.
    sent: AtomicBool,
}

impl Wake for Alarm {
    fn wake(self: Arc<Self>) {
        if !self.sent.swap(true, Ordering::AcqRel) {
            let _ = unsafe { PostMessageW(Some(HWND(self.window as _)), WM_WAKE, WPARAM(self.task as usize), LPARAM(0)) };
        }
    }
}

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static TASKS: RefCell<HashMap<u64, Task>> = RefCell::default();
    static TIMERS: RefCell<HashMap<u64, Waker>> = RefCell::default();
}

fn next() -> u64 {
    NEXT.replace(NEXT.get() + 1)
}

/// Called once, before anything else here. `other` gets the messages that aren't the executor's.
pub fn start(name: PCWSTR, title: PCWSTR, other: WNDPROC) -> Result<HWND> {
    unsafe {
        let class = WNDCLASSW { lpszClassName: name, lpfnWndProc: other, ..Default::default() };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0), name, title, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None,
        )?;
        WINDOW.set(window.0 as isize);
        Ok(window)
    }
}

/// The hidden window that gets the program's own messages.
pub fn window() -> HWND {
    HWND(WINDOW.get() as _)
}

/// The executor's share of its window's messages.
pub fn message(message: u32, w: WPARAM) -> Option<LRESULT> {
    match message {
        WM_WAKE => run(w.0 as u64),
        WM_TIMER => {
            let waker = TIMERS.with_borrow_mut(|t| t.remove(&(w.0 as u64)));
            unsafe { _ = KillTimer(Some(HWND(WINDOW.get() as _)), w.0) };
            if let Some(waker) = waker {
                waker.wake();
            }
        }
        _ => return None,
    }
    Some(LRESULT(0))
}

pub fn spawn(scope: Scope, work: impl Future<Output = ()> + 'static) {
    let id = next();
    let waker = Arc::new(Alarm { window: WINDOW.get(), task: id, sent: AtomicBool::new(false) });
    TASKS.with_borrow_mut(|t| t.insert(id, Task { scope, work: Some(Box::pin(work)), again: false, waker: waker.clone() }));
    waker.wake();
}

pub fn new_scope() -> Scope {
    next()
}

/// Ends every task of `scope`. One that is running right now ends at its next await.
pub fn end(scope: Scope) {
    let ended: Vec<Task> = TASKS.with_borrow_mut(|t| t.extract_if(|_, task| task.scope == scope).map(|(_, task)| task).collect());
    drop(ended);
}

fn run(id: u64) {
    let taken = TASKS.with_borrow_mut(|t| {
        let task = t.get_mut(&id)?;
        task.waker.sent.store(false, Ordering::Release);
        let work = task.work.take();
        task.again = work.is_none();
        Some((work?, task.waker.clone()))
    });
    let Some((mut work, alarm)) = taken else { return };
    let done = work.as_mut().poll(&mut Context::from_waker(&alarm.clone().into())).is_ready();
    let (ended, again) = TASKS.with_borrow_mut(|t| match t.get_mut(&id) {
        Some(task) if !done => {
            task.work = Some(work);
            (None, std::mem::take(&mut task.again))
        }
        // Finished, or its window closed while it ran. What it holds is dropped below, outside the borrow.
        _ => (Some((t.remove(&id), work)), false),
    });
    drop(ended);
    if again {
        alarm.wake();
    }
}

/// The two ends of one answer. Dropping the sender without an answer is an error at the other end, never a hang.
pub struct Sender<T>(Arc<Mutex<Answer<T>>>);
pub struct Receiver<T>(Arc<Mutex<Answer<T>>>);

struct Answer<T> {
    value: Option<T>,
    gone: bool,
    waker: Option<Waker>,
}

pub fn answer<T>() -> (Sender<T>, Receiver<T>) {
    let shared = Arc::new(Mutex::new(Answer { value: None, gone: false, waker: None }));
    (Sender(shared.clone()), Receiver(shared))
}

impl<T> Sender<T> {
    pub fn send(self, value: T) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).value = Some(value);
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let waker = {
            let mut answer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            answer.gone = true;
            answer.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Future for Receiver<T> {
    type Output = Result<T>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<T>> {
        let mut answer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(value) = answer.value.take() {
            return Poll::Ready(Ok(value));
        }
        if answer.gone {
            return Poll::Ready(Err(anyhow!("The work ended without an answer")));
        }
        answer.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// Runs slow work on a thread of its own.
pub fn thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (sender, receiver) = answer();
    std::thread::spawn(move || sender.send(work()));
    receiver
}

/// Items from other threads, taken one at a time on the window thread.
pub struct Inbox<T>(Arc<Mutex<(std::collections::VecDeque<T>, Option<Waker>)>>);

impl<T> Clone for Inbox<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Default for Inbox<T> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new((Default::default(), None))))
    }
}

impl<T> Inbox<T> {
    pub fn push(&self, item: T) {
        let waker = {
            let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            inner.0.push_back(item);
            inner.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    pub async fn take(&self) -> T {
        std::future::poll_fn(|cx| {
            let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            match inner.0.pop_front() {
                Some(item) => Poll::Ready(item),
                None => {
                    inner.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

pub struct Sleep {
    timer: u64,
    length: Duration,
    set: bool,
}

pub fn sleep(length: Duration) -> Sleep {
    Sleep { timer: next(), length, set: false }
}

impl Future for Sleep {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let waiting = TIMERS.with_borrow_mut(|t| t.contains_key(&self.timer) && t.insert(self.timer, cx.waker().clone()).is_some());
        if waiting {
            return Poll::Pending;
        }
        if self.set {
            return Poll::Ready(());
        }
        self.set = true;
        TIMERS.with_borrow_mut(|t| t.insert(self.timer, cx.waker().clone()));
        let length = self.length.as_millis().min(i32::MAX as u128) as u32;
        unsafe { SetTimer(Some(HWND(WINDOW.get() as _)), self.timer as usize, length, None) };
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        if TIMERS.with_borrow_mut(|t| t.remove(&self.timer)).is_some() {
            unsafe { _ = KillTimer(Some(HWND(WINDOW.get() as _)), self.timer as usize) };
        }
    }
}

/// `work`, or `None` when it takes longer than `length`.
pub async fn within<T>(length: Duration, work: impl Future<Output = T>) -> Option<T> {
    let mut work = std::pin::pin!(work);
    let mut sleep = std::pin::pin!(sleep(length));
    std::future::poll_fn(|cx| match work.as_mut().poll(cx) {
        Poll::Ready(value) => Poll::Ready(Some(value)),
        Poll::Pending => sleep.as_mut().poll(cx).map(|()| None),
    })
    .await
}

/// Runs the loop until the program quits.
pub fn run_loop() {
    unsafe {
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use windows::core::w;

    unsafe extern "system" fn only_ours(window: HWND, kind: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        message(kind, w).unwrap_or_else(|| unsafe { DefWindowProcW(window, kind, w, l) })
    }

    fn pump(until: impl Fn() -> bool) {
        let start = std::time::Instant::now();
        let mut message = MSG::default();
        while !until() {
            assert!(start.elapsed() < Duration::from_secs(5), "nothing happened for five seconds");
            unsafe {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn tasks_wait_wake_nest_and_end() {
        start(w!("VantaExecTest"), w!(""), Some(only_ours)).unwrap();

        // An answer from another thread, and a timer.
        let got = Rc::new(Cell::new(0));
        let seen = got.clone();
        spawn(PROGRAM, async move {
            sleep(Duration::from_millis(20)).await;
            seen.set(thread(|| 7).await.unwrap());
        });
        pump(|| got.get() == 7);

        // A task that runs its own loop doesn't stop the others, and a wake it gets meanwhile isn't lost.
        let order = Rc::new(RefCell::new(Vec::new()));
        let (outer, inner) = (order.clone(), order.clone());
        let inbox = Inbox::default();
        let sender = inbox.clone();
        let done = Rc::new(Cell::new(false));
        let other = done.clone();
        spawn(PROGRAM, async move {
            let mut first = true;
            std::future::poll_fn(|cx| {
                if first {
                    first = false;
                    sender.push(1);
                    let woken = Arc::new(AtomicBool::new(false));
                    let (flag, waker) = (woken.clone(), cx.waker().clone());
                    std::thread::spawn(move || {
                        waker.wake();
                        flag.store(true, Ordering::Release);
                    });
                    pump(|| other.get() && woken.load(Ordering::Acquire));
                    outer.borrow_mut().push("outer");
                    return Poll::Pending;
                }
                Poll::Ready(())
            })
            .await;
            outer.borrow_mut().push("end");
        });
        let flag = done.clone();
        spawn(PROGRAM, async move {
            inbox.take().await;
            inner.borrow_mut().push("inner");
            flag.set(true);
        });
        pump(|| order.borrow().len() == 3);
        assert_eq!(*order.borrow(), ["inner", "outer", "end"]);

        // Nothing outlives its scope, and what it held is released.
        let held = Rc::new(());
        let (scope, inside) = (new_scope(), held.clone());
        spawn(scope, async move {
            sleep(Duration::from_secs(60)).await;
            drop(inside);
        });
        let ran = Rc::new(Cell::new(false));
        pump(|| {
            let ran = ran.clone();
            spawn(PROGRAM, async move { ran.set(true) });
            TIMERS.with_borrow(|t| !t.is_empty())
        });
        end(scope);
        assert_eq!(Rc::strong_count(&held), 1);
        assert!(TIMERS.with_borrow(|t| t.is_empty()));

        // A dropped sender is an error, and a slow answer is given up on.
        let result = Rc::new(RefCell::new(None));
        let out = result.clone();
        spawn(PROGRAM, async move {
            let (sender, receiver) = answer::<()>();
            drop(sender);
            let gone = receiver.await.is_err();
            let (_kept, receiver) = answer::<()>();
            let late = within(Duration::from_millis(10), receiver).await.is_none();
            *out.borrow_mut() = Some((gone, late));
        });
        pump(|| result.borrow().is_some());
        assert_eq!(*result.borrow(), Some((true, true)));
    }
}

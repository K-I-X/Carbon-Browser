//! The test channel: one JSON request per line on a pipe that only this Windows user can open. Only in builds with the
//! feature `qa`. Mouse, keyboard and pictures are the tests' own work, from outside, as a person's are.
use crate::{app::app, com::wide, exec::{self, Inbox}, log, window};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{BufRead, BufReader, Write},
    os::windows::io::{FromRawHandle, OwnedHandle},
    sync::mpsc,
};
use windows::Win32::{
    Foundation::{HLOCAL, LocalFree},
    Security::{Authorization::*, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES},
    Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX},
    System::Pipes::*,
};
use windows::core::w;

thread_local! {
    /// The entries of the last menu a page showed.
    pub static MENU: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) };
}

type Asked = (Value, mpsc::Sender<Value>);

pub fn start() {
    let inbox = Inbox::<Asked>::default();
    let from = inbox.clone();
    std::thread::spawn(move || {
        if let Err(error) = serve(&from) {
            log::error("the test channel", &error);
        }
    });
    exec::spawn(exec::PROGRAM, async move {
        loop {
            let (request, reply) = inbox.take().await;
            exec::spawn(exec::PROGRAM, async move {
                let answer = match handle(&request).await {
                    Ok(value) => json!({ "ok": value }),
                    Err(error) => json!({ "err": format!("{error:#}") }),
                };
                _ = reply.send(answer);
            });
        }
    });
}

fn serve(inbox: &Inbox<Asked>) -> Result<()> {
    let name = wide(format!(r"\\.\pipe\vanta-qa-{}", std::process::id()));
    unsafe {
        let mut who = PSECURITY_DESCRIPTOR::default();
        // The owner and nobody else.
        ConvertStringSecurityDescriptorToSecurityDescriptorW(w!("D:P(A;;GA;;;OW)"), SDDL_REVISION_1, &mut who, None)?;
        let rights = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: who.0,
            bInheritHandle: false.into(),
        };
        let pipe = CreateNamedPipeW(
            name.ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            1 << 16,
            1 << 16,
            0,
            Some(&rights),
        );
        _ = LocalFree(Some(HLOCAL(who.0)));
        if pipe.is_invalid() {
            return Err(windows::core::Error::from_thread().into());
        }
        let file = File::from(OwnedHandle::from_raw_handle(pipe.0));
        loop {
            // An error here means that someone was connected before we asked.
            _ = ConnectNamedPipe(pipe, None);
            let mut lines = BufReader::new(&file).lines();
            while let Some(Ok(line)) = lines.next() {
                let (sender, receiver) = mpsc::channel();
                inbox.push((serde_json::from_str(&line).unwrap_or(Value::Null), sender));
                let Ok(answer) = receiver.recv() else { break };
                if writeln!(&file, "{answer}").is_err() {
                    break;
                }
            }
            _ = DisconnectNamedPipe(pipe);
        }
    }
}

async fn handle(request: &Value) -> Result<Value> {
    let text = |key: &str| request[key].as_str().unwrap_or_default();
    let window = match text("window") {
        "" => window::all().into_iter().next(),
        id => window::all().into_iter().find(|w| w.id == id),
    };
    match text("op") {
        "state" => Ok(app().report()),
        // What the interface's page comes to when it runs a script.
        "ui" => {
            let view = window.context("No such window")?.interface.borrow().clone().context("No interface")?;
            view.eval(text("script")).await
        }
        "page" => {
            let page = app().page(text("tab")).context("That tab has no page")?;
            page.view.eval(text("script")).await
        }
        "devtools" => {
            let page = app().page(text("tab")).context("That tab has no page")?;
            // A page that is made to crash never answers.
            let work = page.view.devtools(text("method"), request["args"].clone());
            exec::within(std::time::Duration::from_secs(3), work).await.unwrap_or(Ok(Value::Null))
        }
        // The same commands the interface sends.
        "call" => {
            let window = window.context("No such window")?;
            let request = serde_json::from_value(json!({ "id": 0, "area": text("area"), "args": request["args"] }))?;
            crate::areas::run(&window, request).await
        }
        // As if the tabs had been unused for so long.
        "rest" => {
            app().rest_as_if(request["minutes"].as_f64().unwrap_or(0.0), request["pressure"] == true).await;
            Ok(Value::Null)
        }
        "search" => crate::search::qa::stand_in(request).await,
        "menu" => Ok(json!(MENU.take())),
        "quit" => {
            app().quit();
            Ok(Value::Null)
        }
        other => bail!("No test request is called {other:?}"),
    }
}

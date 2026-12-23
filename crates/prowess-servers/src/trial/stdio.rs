// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! A server that is a program: one message per line.

use super::session::{Fault, Question, Wire, answer};
use super::{Setting, Trouble};
use prowess_source::{hide, run};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// A file of 16 MiB in base64 has to fit.
const LONGEST_LINE: u64 = 32 * 1024 * 1024;
const WAITING_LINES: usize = 16;
/// How much of its other output is kept.
const SAID: usize = 4 * 1024;
const GOODBYE: Duration = Duration::from_millis(1500);
const NO_METHOD: i64 = -32601;

/// What programs need to work at all. Other variables could be keys that this
/// server has no business with.
const BASIC: &[&str] = &[
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "TERM",
    "LANG",
    "LC_ALL",
    "TMPDIR",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
    "APPDATA",
    "COMSPEC",
    "HOMEDRIVE",
    "HOMEPATH",
    "LOCALAPPDATA",
    "NUMBER_OF_PROCESSORS",
    "OS",
    "PATHEXT",
    "PROCESSOR_ARCHITECTURE",
    "PROGRAMDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "SYSTEMDRIVE",
    "SYSTEMROOT",
    "TEMP",
    "TMP",
    "USERNAME",
    "USERPROFILE",
    "WINDIR",
];

pub(super) struct Start {
    pub command: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub folder: PathBuf,
}

pub(super) struct Program {
    how: Start,
    program: PathBuf,
    env: Vec<(String, OsString)>,
    running: Running,
    noise: bool,
}

struct Running {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<Vec<u8>>,
    said: Arc<Mutex<Vec<u8>>>,
}

impl Program {
    pub fn start(how: Start, setting: &Setting) -> Result<Self, Trouble> {
        let is_path = how.command.contains(['/', '\\']);
        let program = if is_path {
            Some(how.folder.join(&how.command)).filter(|path| path.is_file())
        } else {
            (setting.program)(&how.command)
        };
        let program = program.ok_or_else(|| Trouble::NoProgram(how.command.clone()))?;
        if !how.folder.is_dir() {
            let folder = how.folder.display();
            return Err(Trouble::NoStart(format!("there is no folder {folder}")));
        }
        let basic = BASIC.iter();
        let mut env: Vec<(String, OsString)> = basic
            .filter_map(|name| Some((name.to_string(), std::env::var_os(name)?)))
            .collect();
        env.push(("PATH".into(), setting.path.clone()));
        env.extend(
            how.env
                .iter()
                .map(|(name, value)| (name.clone(), value.into())),
        );
        let running = Running::new(&how, &program, &env)?;
        Ok(Self {
            how,
            program,
            env,
            running,
            noise: false,
        })
    }
}

impl Running {
    fn new(how: &Start, program: &PathBuf, env: &[(String, OsString)]) -> Result<Self, Trouble> {
        let mut command = Command::new(program);
        command
            .args(&how.args)
            .current_dir(&how.folder)
            .env_clear()
            .envs(env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide(&mut command);
        // A group of its own, to end what it starts as well.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command
            .spawn()
            .map_err(|error| Trouble::NoStart(error.to_string()))?;
        let (send, lines) = sync_channel(WAITING_LINES);
        if let Some(output) = child.stdout.take() {
            thread::spawn(move || {
                let mut output = BufReader::new(output);
                loop {
                    let mut line = Vec::new();
                    let read = (&mut output)
                        .take(LONGEST_LINE)
                        .read_until(b'\n', &mut line);
                    // Nobody listens any more, or it has closed its output.
                    if !read.is_ok_and(|read| read > 0) || send.send(line).is_err() {
                        return;
                    }
                }
            });
        }
        let said = Arc::new(Mutex::new(Vec::new()));
        if let Some(mut errors) = child.stderr.take() {
            let said = Arc::clone(&said);
            thread::spawn(move || {
                let mut part = [0; 1024];
                while let Ok(read @ 1..) = errors.read(&mut part) {
                    let mut said = said.lock().unwrap_or_else(PoisonError::into_inner);
                    said.extend_from_slice(&part[..read]);
                    let extra = said.len().saturating_sub(SAID);
                    said.drain(..extra);
                }
            });
        }
        Ok(Self {
            input: child.stdin.take(),
            child,
            lines,
            said,
        })
    }

    fn send(&mut self, message: &Value) -> bool {
        let line = format!("{message}\n");
        let input = self.input.as_mut();
        input.is_some_and(|input| input.write_all(line.as_bytes()).is_ok() && input.flush().is_ok())
    }

    /// It has closed its output, so it is about to end.
    fn ended(&mut self) -> Fault {
        let until = Instant::now() + GOODBYE;
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => return Trouble::Stopped(status.code()).into(),
                Ok(None) if Instant::now() < until => thread::sleep(Duration::from_millis(10)),
                _ => return Trouble::Stopped(None).into(),
            }
        }
    }
}

impl Drop for Running {
    /// Asks it to go by closing its input, and ends it if it stays.
    fn drop(&mut self) {
        self.input = None;
        let until = Instant::now() + GOODBYE;
        while Instant::now() < until {
            if !matches!(self.child.try_wait(), Ok(None)) {
                // Its group can outlive it. Windows has no such thing.
                if cfg!(windows) {
                    return;
                }
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        // `npx` and others start the real server as a program of their own.
        let id = self.child.id();
        let mut end = if cfg!(windows) {
            let mut end = Command::new("taskkill");
            end.args(["/T", "/F", "/PID", &id.to_string()]);
            end
        } else {
            let mut end = Command::new("kill");
            end.args(["-KILL", "--", &format!("-{id}")]);
            end
        };
        // If this fails, the program itself is still ended below.
        drop(run(&mut end, None, Duration::from_secs(5)));
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

impl Wire for Program {
    fn ask(&mut self, question: &Question, wait: Duration) -> Result<Value, Fault> {
        let until = Instant::now().checked_add(wait);
        // If it has ended, reading says so, after what it still had to say.
        self.running.send(question.message);
        loop {
            let left = until.map_or(wait, |until| {
                until.saturating_duration_since(Instant::now())
            });
            let line = match self.running.lines.recv_timeout(left) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => return Err(Fault::Quiet(wait)),
                Err(RecvTimeoutError::Disconnected) => return Err(self.running.ended()),
            };
            if line.trim_ascii().is_empty() {
                continue;
            }
            let Ok(message @ Value::Object(_)) = serde_json::from_slice::<Value>(&line) else {
                self.noise = true;
                continue;
            };
            // Older servers may ask something themselves, and wait for it.
            if let (Some(method), Some(id)) = (message.get("method"), message.get("id")) {
                let reply = if method == "ping" {
                    json!({ "jsonrpc": "2.0", "id": id, "result": {} })
                } else {
                    let error = json!({ "code": NO_METHOD, "message": "not supported" });
                    json!({ "jsonrpc": "2.0", "id": id, "error": error })
                };
                self.running.send(&reply);
                continue;
            }
            if let Some(answer) = answer(message, question.id) {
                return answer;
            }
        }
    }

    fn tell(&mut self, message: &Value, _: &str) {
        // If it has ended, the next question finds out.
        self.running.send(message);
    }

    fn may_ignore(&self) -> bool {
        true
    }

    fn again(&mut self) -> Result<(), Trouble> {
        self.running = Running::new(&self.how, &self.program, &self.env)?;
        Ok(())
    }

    fn end(self: Box<Self>) -> (Option<String>, bool) {
        let said = Arc::clone(&self.running.said);
        let noise = self.noise;
        drop(self);
        let said = said.lock().unwrap_or_else(PoisonError::into_inner);
        let text = String::from_utf8_lossy(&said).trim().to_string();
        ((!text.is_empty()).then_some(text), noise)
    }
}

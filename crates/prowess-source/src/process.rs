// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Running another program: without a window, without input from the user, and
//! never for longer than it was given.

use crate::Stop;
use std::io::{ErrorKind, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use thiserror::Error;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Error)]
pub enum RunError {
    #[error("the program was not found")]
    NotFound,
    #[error("it took longer than {} seconds", .0.as_secs())]
    Timeout(Duration),
    #[error("stopped")]
    Stopped,
    #[error("{0}")]
    Failed(String),
}

#[derive(Debug)]
pub struct Ran {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Without this, every call from a program that has no console itself, such as
/// the desktop app, opens a terminal window.
pub fn hide(command: &mut Command) {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(command, CREATE_NO_WINDOW);
    #[cfg(not(windows))]
    let _ = command;
}

/// Runs it to its end. That it failed is for the caller to see in the status.
pub fn run(
    command: &mut Command,
    input: Option<Vec<u8>>,
    timeout: Duration,
) -> Result<Ran, RunError> {
    run_until(command, input, timeout, None)
}

/// Ends a program and what it has started. On Unix it has to lead a group of
/// its own.
pub fn end_all(child: &mut Child) {
    let id = child.id();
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
    drop(child.kill());
    drop(child.wait());
}

/// Like `run`, for something that a person may stop.
pub(crate) fn run_until(
    command: &mut Command,
    input: Option<Vec<u8>>,
    timeout: Duration,
    stop: Option<&Stop>,
) -> Result<Ran, RunError> {
    hide(command);
    // Only then, because Ctrl+C in a terminal does not reach another group.
    #[cfg(unix)]
    if stop.is_some() {
        std::os::unix::process::CommandExt::process_group(command, 0);
    }
    let failed = |error: std::io::Error| RunError::Failed(error.to_string());
    let mut child = command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => RunError::NotFound,
            _ => failed(error),
        })?;

    // All three pipes move at once, or a full buffer would deadlock.
    let writer = child.stdin.take().zip(input).map(|(mut pipe, bytes)| {
        // A broken pipe here means that it failed; its exit status says why.
        thread::spawn(move || drop(pipe.write_all(&bytes)))
    });
    let reader = |pipe: Option<Box<dyn Read + Send>>| {
        thread::spawn(move || {
            let mut bytes = Vec::new();
            pipe.map_or(Ok(0), |mut pipe| pipe.read_to_end(&mut bytes))
                .map(|_| bytes)
        })
    };
    let stdout = reader(child.stdout.take().map(|p| Box::new(p) as _));
    let stderr = reader(child.stderr.take().map(|p| Box::new(p) as _));

    let deadline = Instant::now() + timeout;
    let mut pause = Duration::from_millis(1);
    let status = loop {
        match child.try_wait().map_err(failed)? {
            Some(status) => break status,
            None if stop.is_some_and(Stop::is_stopped) => {
                end_all(&mut child);
                return Err(RunError::Stopped);
            }
            None if Instant::now() > deadline => {
                // Already exiting is fine; the timeout is what we report.
                drop(child.kill());
                drop(child.wait());
                return Err(RunError::Timeout(timeout));
            }
            None => {
                thread::sleep(pause);
                pause = (pause * 2).min(Duration::from_millis(25));
            }
        }
    };
    if let Some(writer) = writer {
        writer
            .join()
            .map_err(|_| RunError::Failed("the input thread failed".into()))?;
    }
    let collect = |handle: thread::JoinHandle<std::io::Result<Vec<u8>>>| {
        handle
            .join()
            .map_err(|_| RunError::Failed("the output thread failed".into()))?
            .map_err(failed)
    };
    Ok(Ran {
        status,
        stdout: collect(stdout)?,
        stderr: collect(stderr)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_is_stopped_with_all_it_has_started() {
        let stop = Stop::default();
        let other = stop.clone();
        let start = Instant::now();
        let mut command = Command::new("git");
        command.args(["-c", "alias.wait=!sleep 60", "wait"]);
        let stopping = thread::spawn(move || {
            thread::sleep(Duration::from_millis(500));
            other.stop()
        });
        let mut ran = None;
        let done = stop.watch(|| {
            ran = Some(run_until(
                &mut command,
                None,
                Duration::from_secs(50),
                Some(&stop),
            ));
        });
        assert!(stopping.join().is_ok_and(|stopped| stopped));
        assert_eq!(done, None);
        assert!(matches!(ran, Some(Err(RunError::Stopped))), "{ran:?}");
        assert!(start.elapsed() < Duration::from_secs(20));
    }
}

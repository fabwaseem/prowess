// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The `prowess` command. It turns arguments into engine calls and results
//! into text or JSON; the decisions live in the engine.

mod args;
mod commands;
mod failure;
mod mcp;
mod sarif;
mod ui;

use args::Cli;
use clap::Parser;
use failure::{Failure, Outcome, exit};
use serde_json::json;
use std::process::ExitCode;
use ui::{RED, Ui, clean_lines, paint};

/// Windows gives a program 1 MiB, and reading the arguments of this many
/// commands takes more than that without optimisation.
const STACK: usize = 8 * 1024 * 1024;

fn main() -> ExitCode {
    let work = std::thread::Builder::new().stack_size(STACK).spawn(start);
    match work.map(std::thread::JoinHandle::join) {
        Ok(Ok(code)) => code,
        // It has said why already.
        Ok(Err(_)) => ExitCode::from(101),
        Err(error) => {
            anstream::eprintln!("{}: {error}", paint(RED.bold(), "error"));
            ExitCode::from(exit::FAILED)
        }
    }
}

fn start() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            // Before parsing succeeds, the flag has to be found by hand.
            let wants_json = std::env::args_os().any(|arg| arg == "--json");
            if wants_json && error.use_stderr() {
                let text = error.render().to_string();
                let first = text.lines().next().unwrap_or_default();
                let message = first.strip_prefix("error: ").unwrap_or(first);
                println!("{}", failed(None, &Failure::usage(message)));
                return ExitCode::from(exit::USAGE);
            }
            error.exit()
        }
    };
    let ui = Ui::new(&cli.global);
    let name = cli.command.name();
    match commands::run(cli.command, &ui) {
        Ok(Outcome { data, exit }) => {
            if ui.is_json() {
                ui.json_document(
                    &json!({ "schema": 1, "command": name, "ok": true, "data": data }),
                );
            }
            ExitCode::from(exit)
        }
        Err(failure) => {
            if ui.is_json() {
                ui.json_document(&failed(Some(name), &failure));
            } else {
                anstream::eprintln!(
                    "{}: {}",
                    paint(RED.bold(), "error"),
                    clean_lines(&failure.message)
                );
                if let Some(hint) = &failure.hint {
                    anstream::eprintln!("  {} {}", paint(ui::CYAN, "hint:"), clean_lines(hint));
                }
            }
            ExitCode::from(failure.exit)
        }
    }
}

fn failed(command: Option<&str>, failure: &Failure) -> serde_json::Value {
    json!({
        "schema": 1,
        "command": command,
        "ok": false,
        "error": { "code": failure.code, "message": failure.message, "hint": failure.hint },
    })
}

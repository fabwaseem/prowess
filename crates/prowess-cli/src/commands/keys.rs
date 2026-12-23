// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Keys of servers in the system's safe.

use super::App;
use crate::args::ChangeArgs;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, clean, paint, path};
use prowess_agents::Agent;
use prowess_engine::KeysTo;
use serde_json::json;
use std::ffi::OsString;

impl App<'_> {
    pub(super) fn protect_servers(
        &self,
        names: &[String],
        back: bool,
        wanted: &[String],
        change: &ChangeArgs,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(change.scope.global)?;
        let agents: Vec<&'static Agent> = if wanted.is_empty() {
            prowess_agents::agents()
        } else {
            self.choose_agents(wanted, &context)?
        };
        let to = if back { KeysTo::File } else { KeysTo::Safe };
        let mut plans = Vec::new();
        for name in names {
            let plan = self.engine.plan_keys(&context, name, to, &agents)?;
            if plan.steps.is_empty() {
                let none = if back {
                    "has no keys in the system's safe"
                } else {
                    "has no keys in plain text that can be moved; those of a website cannot"
                };
                self.ui.warn(format!("{} {none}", clean(name)));
            }
            for step in &plan.steps {
                self.ui.say(format!(
                    "{} {} of {} for {}",
                    if back {
                        "Write into the file:"
                    } else {
                        "Move into the system's safe:"
                    },
                    clean(&step.names.join(", ")),
                    paint(BOLD, clean(name)),
                    step.agent
                ));
                self.ui.say(format!("    in {}", path(&step.path)));
            }
            plans.push(plan);
        }
        plans.retain(|plan| !plan.steps.is_empty());
        let document = |applied: bool| json!({ "plans": plans, "applied": applied });
        if plans.is_empty() {
            self.ui.say("Nothing to do.");
            return Outcome::ok(document(false));
        }
        if back {
            self.ui.say("Every program you run can read them there.");
        } else {
            self.ui.say("The agent then starts Prowess, which starts the server with them. Older changes to the server that have a key in them can no longer be undone.");
        }
        if change.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            return Outcome::ok(document(false));
        }
        self.ui.confirm("Go ahead?", change.yes)?;
        for plan in &plans {
            self.engine.apply_keys(&context, plan)?;
        }
        self.ui.say("Done. Agents notice it when they start again.");
        Outcome::ok(document(true))
    }

    pub(super) fn kept_keys(&self, forget: Option<&str>, yes: bool) -> Result<Outcome, Failure> {
        if let Some(place) = forget {
            let question = format!(
                "Delete the keys in {} for good? A server that uses them stops working.",
                clean(place)
            );
            self.ui.confirm(&question, yes)?;
            let keys = self.engine.forget_keys(place)?;
            self.ui
                .say(format!("Deleted {}.", clean(&keys.names.join(", "))));
            return Outcome::ok(json!({ "forgotten": keys }));
        }
        let kept = self.engine.kept_keys()?;
        if kept.is_empty() {
            self.ui
                .say("Prowess has put no keys into the system's safe.");
        }
        for keys in &kept {
            self.ui.data(format!(
                "{}  {} of {}",
                clean(&keys.place),
                clean(&keys.names.join(", ")),
                paint(BOLD, clean(&keys.server))
            ));
        }
        Outcome::ok(json!({ "keys": kept }))
    }

    /// Says nothing: what is written belongs to the server.
    pub(super) fn with_keys(
        &self,
        place: &str,
        names: &[String],
        program: &[OsString],
    ) -> Result<Outcome, Failure> {
        let (first, args) = program.split_first().expect("clap asks for one");
        let first = first.to_string_lossy();
        let mut command = self.engine.with_keys(place, names, &first, args)?;
        let failed = |error: std::io::Error| {
            let message = format!("{} could not be started: {error}", clean(&first));
            Failure::new("no-program", message)
        };
        // The server takes the place of Prowess, so that whoever ends it
        // ends the server.
        #[cfg(unix)]
        return Err(failed(std::os::unix::process::CommandExt::exec(
            &mut command,
        )));
        #[cfg(not(unix))]
        {
            let status = command.status().map_err(failed)?;
            let code = status.code().and_then(|code| u8::try_from(code).ok());
            Outcome::with(serde_json::Value::Null, code.unwrap_or(1))
        }
    }
}

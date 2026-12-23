// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Publishing a new version of the skills in a repository.

use super::App;
use crate::args::PublishArgs;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, clean, count, paint};
use prowess_engine::NewVersion;
use serde_json::json;

fn wanted(text: &str) -> Result<NewVersion, Failure> {
    Ok(match text {
        "patch" => NewVersion::Patch,
        "minor" => NewVersion::Minor,
        "major" => NewVersion::Major,
        other => {
            let plain = other.strip_prefix('v').unwrap_or(other);
            let version = plain.parse().map_err(|_| {
                Failure::usage(format!(
                    "`{other}` is no version; use patch, minor, major or one such as 1.2.0"
                ))
            })?;
            NewVersion::Exact(version)
        }
    })
}

impl App<'_> {
    pub(super) fn publish(&self, args: &PublishArgs) -> Result<Outcome, Failure> {
        let version = wanted(&args.version)?;
        let release = self.engine.plan_release(&self.cwd, &version)?;
        self.ui.say(format!(
            "{} with {}{}.",
            paint(BOLD, clean(&release.tag)),
            count(release.skills, "skill"),
            match &release.last {
                Some(last) => format!(", after {}", clean(last)),
                None => ", the first version".into(),
            }
        ));
        for line in release.notes.lines() {
            self.ui.data(format!("  {}", clean(line)));
        }
        for warning in &release.warnings {
            self.ui.warn(clean(warning));
        }
        let remote = release.remote.as_deref();
        let push = match (args.push, remote) {
            (true, None) => {
                return Err(Failure::new(
                    "no-remote",
                    "this repository has no remote to send it to",
                ));
            }
            (push, _) => push,
        };
        if args.dry_run {
            return Outcome::ok(json!({ "release": release, "pushed": false }));
        }
        let question = match remote.filter(|_| push) {
            Some(remote) => format!(
                "Write the tag {} and send it to {}?",
                release.tag,
                clean(remote)
            ),
            None => format!("Write the tag {}?", release.tag),
        };
        self.ui.confirm(&question, args.yes)?;
        self.engine.publish(&release, push)?;
        if push {
            self.ui.say(format!(
                "Published. Others get exactly this with `prowess install <owner>/<repository>@{}`.",
                release.tag
            ));
        } else {
            self.ui.say(format!(
                "Written, and only here so far. `git push {} {}` publishes it.",
                clean(remote.unwrap_or("<remote>")),
                release.tag
            ));
        }
        Outcome::ok(json!({ "release": release, "pushed": push }))
    }
}

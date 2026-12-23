// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands that agents run by themselves.

use super::App;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, YELLOW, clean, count, paint, path, severity};
use prowess_agents::find;
use serde_json::json;

impl App<'_> {
    pub fn hooks(&self, global: bool) -> Result<Outcome, Failure> {
        let list = self.engine.hooks(&self.scope(global)?);
        let mut last = None;
        for hook in &list.hooks {
            let place = (hook.agent, &hook.path);
            if last != Some(place) {
                let name = find(hook.agent).map_or(hook.agent, |agent| agent.name);
                self.ui.data(format!(
                    "{} {}",
                    paint(BOLD, name),
                    paint(DIM, clean(&path(&hook.path)))
                ));
                last = Some(place);
            }
            let off = if hook.off {
                paint(YELLOW, " turned off")
            } else {
                String::new()
            };
            let event = clean(&hook.event);
            self.ui
                .data(format!("  {event}{off}  {}", clean(&hook.what)));
            for finding in &hook.findings {
                let place = match (finding.file.as_str(), finding.line) {
                    ("", _) => String::new(),
                    (file, Some(line)) => format!(" ({}:{line})", clean(file)),
                    (file, None) => format!(" ({})", clean(file)),
                };
                self.ui.data(format!(
                    "    {} {}{place}",
                    severity(finding.severity),
                    finding.title
                ));
            }
        }
        for (file, error) in &list.unreadable {
            self.ui
                .warn(format!("{}: {}", clean(&path(file)), clean(error)));
        }
        if list.hooks.is_empty() {
            self.ui.say("No agent runs anything by itself here, as far as Prowess can see. Plugins can have hooks too: `prowess plugin list`.");
        } else {
            self.ui.say(format!(
                "{}. The agent runs each without asking.",
                count(list.hooks.len(), "hook")
            ));
        }
        Outcome::ok(json!({ "hooks": list.hooks, "unreadable": list.unreadable }))
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Trying whether a skill starts when it should.

use super::App;
use crate::args::{ScopeArg, TestArgs};
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, DIM, clean, count, paint};
use prowess_engine::{Case, Tried};
use serde_json::json;

impl App<'_> {
    pub(super) fn test_skill(&self, args: &TestArgs) -> Result<Outcome, Failure> {
        let ScopeArg { global } = args.scope;
        let context = self.scope(global)?;
        let mut cases = Vec::new();
        if let Some(file) = &args.from {
            let path = self.cwd.join(file);
            let bad = |error: String| {
                Failure::usage(format!("could not read {}: {error}", file.display()))
            };
            let text = std::fs::read(&path).map_err(|error| bad(error.to_string()))?;
            let listed: Vec<Case> =
                serde_json::from_slice(&text).map_err(|error| bad(error.to_string()))?;
            cases.extend(listed);
        }
        for (requests, should) in [(&args.should, true), (&args.should_not, false)] {
            cases.extend(requests.iter().map(|request| Case {
                request: request.clone(),
                should,
            }));
        }
        let test =
            self.engine
                .plan_skill_test(&context, &args.name, None, cases, args.times.into())?;
        self.ui.say(format!(
            "Claude Code would be asked {}, with {} to choose from. It gets their names and descriptions, and no other tool. This goes online and counts towards your use.",
            count(test.cases.len() * test.times, "question"),
            count(test.choice, "skill"),
        ));
        self.ui
            .confirm("Ask it?", args.yes)
            .map_err(|failure| match failure.code {
                "approval-needed" => failure.hint("add --yes to ask it"),
                _ => failure,
            })?;
        self.ui.progress("Waiting for the answers…");
        let tried = self.engine.test_skill(&test)?;
        for one in &tried {
            self.show_tried(one);
        }
        let right = tried.iter().filter(|one| one.is_right()).count();
        self.ui.say(format!(
            "{right} of {} as you expect. A model does not always do the same, so --times 3 says more.",
            tried.len()
        ));
        let code = if right == tried.len() {
            0
        } else {
            exit::FAILED
        };
        Outcome::with(json!({ "test": test, "results": tried }), code)
    }

    fn show_tried(&self, one: &Tried) {
        let mark = if one.is_right() { "right" } else { "wrong" };
        let what = match (&one.failed, one.started) {
            (Some(why), _) => format!("could not be tried: {why}"),
            (None, 0) => "did not start".into(),
            (None, _) if one.times == 1 => "started".into(),
            (None, started) => format!("started {started} of {} times", one.times),
        };
        let others = if one.others.is_empty() {
            String::new()
        } else {
            format!("; instead: {}", one.others.join(", "))
        };
        self.ui.data(format!(
            "{} {} {}",
            paint(BOLD, mark),
            clean(&one.case.request),
            paint(DIM, clean(&format!("({what}{others})")))
        ));
    }
}

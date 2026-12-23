// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use super::App;
use super::change::Also;
use crate::args::ChangeArgs;
use crate::failure::{Failure, Outcome};
use crate::ui::clean;
use serde_json::json;

impl App<'_> {
    pub fn give(
        &self,
        names: &[String],
        agents: &[String],
        change: &ChangeArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        if change.force {
            return Err(Failure::usage("--force does not go with give")
                .hint("it never replaces what an agent has"));
        }
        let context = self.scope(change.scope.global)?;
        let agents = self.choose_agents(agents, &context)?;
        let (plan, left_out) = self.engine.plan_give(&context, names, &agents)?;
        for problem in &left_out {
            self.ui.warn(format!("left out: {}", clean(problem)));
        }
        let mut outcome = self.carry_out(&context, plan, change, change.yes, allow_critical)?;
        outcome.data["left_out"] = json!(left_out);
        Ok(outcome)
    }

    pub fn migrate(
        &self,
        from: &str,
        to: &str,
        change: &ChangeArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        if change.force {
            return Err(Failure::usage("--force does not go with migrate")
                .hint("it never replaces what the second agent has"));
        }
        let context = self.scope(change.scope.global)?;
        let one = |id: &str| Ok::<_, Failure>(self.choose_agents(&[id.into()], &context)?[0]);
        let (from, to) = (one(from)?, one(to)?);
        if from.id == to.id {
            return Err(Failure::usage("name two different agents"));
        }
        let plan = self.engine.plan_migration(&context, from, to)?;
        let mut left_out = plan.left_out;
        left_out.extend(plan.skills.skipped.iter().map(ToString::to_string));
        for problem in &left_out {
            self.ui.warn(format!("left out: {}", clean(problem)));
        }
        if !plan.plugins.is_empty() {
            let names = clean(&plan.plugins.join(", "));
            let hint = match (from.id, to.id) {
                ("gemini-cli", "antigravity") => {
                    ". `agy plugin import gemini` converts them, as Google describes"
                }
                _ => "",
            };
            self.ui.warn(format!(
                "plugins of {} stay with it: {names}{hint}",
                from.name
            ));
        }
        let also = Also::Install(&plan.servers);
        let mut outcome = self.carry_out_with(
            &context,
            plan.skills,
            also,
            change,
            change.yes,
            allow_critical,
        )?;
        if outcome.data["applied"] == true {
            self.ui.say(format!("{} keeps what it has.", from.name));
        }
        outcome.data["left_out"] = json!(left_out);
        outcome.data["plugins"] = json!(plan.plugins);
        Ok(outcome)
    }
}

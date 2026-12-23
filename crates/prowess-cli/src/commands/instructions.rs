// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Files with instructions, such as `AGENTS.md`.

use super::App;
use crate::args::{ApprovalArgs, InstructionsCommand};
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, GREEN, RED, YELLOW, clean, paint};
use prowess_agents::find;
use prowess_engine::{ScopeContext, ShareKind};
use serde_json::json;
use similar::{ChangeTag, TextDiff};

impl App<'_> {
    pub fn instructions(
        &self,
        command: Option<InstructionsCommand>,
        global: bool,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        match command {
            None | Some(InstructionsCommand::List) => self.list_instructions(&context),
            Some(InstructionsCommand::Show { file }) => {
                let found = self.engine.instruction_text(&context, &file)?;
                if found.checksum.is_none() {
                    let error = prowess_engine::EngineError::NoInstructions(found.name);
                    return Err(error.into());
                }
                for line in found.text.lines() {
                    self.ui.data(clean(line));
                }
                Outcome::ok(found)
            }
            Some(InstructionsCommand::Compare { one, other }) => {
                self.compare_instructions(&context, &one, &other)
            }
            Some(InstructionsCommand::Share {
                file,
                agent,
                approval,
            }) => self.share_instructions(&context, &file, &agent, &approval),
            Some(InstructionsCommand::Undo { change, approval }) => {
                self.undo_instructions(&context, change, &approval)
            }
        }
    }

    fn list_instructions(&self, context: &ScopeContext) -> Result<Outcome, Failure> {
        let found = self.engine.instructions(context);
        for file in &found.files {
            let who = names(&file.readers);
            let who = if who.is_empty() {
                paint(YELLOW, "none of your agents reads it")
            } else {
                paint(DIM, format!("read by {who}"))
            };
            let name = clean(&file.name);
            self.ui.data(format!("{} {who}", paint(BOLD, name)));
            if !file.passed_over.is_empty() {
                let who = names(&file.passed_over);
                let line = format!("  not by {who}: another file comes first there");
                self.ui.data(paint(DIM, line));
            }
            if !file.too_long_for.is_empty() {
                let who = names(&file.too_long_for);
                self.ui.warn(format!("  too long for {who}"));
            }
        }
        for one in found.agents.iter().filter(|one| one.reads.is_empty()) {
            if let Some(main) = &one.main {
                let line = format!(
                    "{} finds nothing here; it would read {main}",
                    name(one.agent)
                );
                self.ui.say(paint(DIM, line));
            }
        }
        Outcome::ok(found)
    }

    fn compare_instructions(
        &self,
        context: &ScopeContext,
        one: &str,
        other: &str,
    ) -> Result<Outcome, Failure> {
        let one = self.engine.instruction_text(context, one)?;
        let other = self.engine.instruction_text(context, other)?;
        let diff = TextDiff::from_lines(&one.text, &other.text);
        for (index, group) in diff.grouped_ops(3).iter().enumerate() {
            if index > 0 {
                self.ui.data(paint(DIM, "…"));
            }
            for change in group.iter().flat_map(|op| diff.iter_changes(op)) {
                let (sign, style) = match change.tag() {
                    ChangeTag::Delete => ("-", RED),
                    ChangeTag::Insert => ("+", GREEN),
                    ChangeTag::Equal => (" ", DIM),
                };
                let line = clean(change.value().trim_end());
                self.ui.data(paint(style, format!("{sign} {line}")));
            }
        }
        let same = one.text == other.text;
        if same {
            self.ui.say("They say the same.");
        }
        Outcome::ok(json!({ "one": one.name, "other": other.name, "same": same }))
    }

    fn share_instructions(
        &self,
        context: &ScopeContext,
        file: &str,
        agents: &[String],
        approval: &ApprovalArgs,
    ) -> Result<Outcome, Failure> {
        let to = if agents.is_empty() {
            let mut found = self.engine.detected_agents();
            found.retain(|agent| prowess_agents::guide(agent.id).is_some());
            found
        } else {
            self.choose_agents(agents, context)?
        };
        let plan = self.engine.plan_share_instructions(context, file, &to)?;
        if !plan.fine.is_empty() {
            let line = format!("{} read it already.", names(&plan.fine));
            self.ui.say(paint(DIM, line));
        }
        for share in &plan.shares {
            let what = match share.kind {
                ShareKind::Refer => "gets a file that points to it",
                ShareKind::Add => "gets a first line that points to it in",
                ShareKind::Copy => "gets a copy",
            };
            let (who, file) = (name(share.agent), clean(&share.name));
            self.ui.say(format!("{} {what}: {file}", paint(BOLD, who)));
        }
        for (agent, why) in &plan.left {
            self.ui
                .warn(format!("{} is left alone: {}", name(agent), clean(why)));
        }
        let data = |applied: bool| json!({ "plan": plan, "applied": applied });
        if plan.shares.is_empty() {
            self.ui.say("Nothing to do.");
            return Outcome::ok(data(false));
        }
        if approval.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            return Outcome::ok(data(false));
        }
        self.ui.confirm("Go ahead?", approval.yes)?;
        self.engine.share_instructions(context, &plan)?;
        self.ui.say(format!(
            "{} {}",
            paint(GREEN, "Done."),
            paint(DIM, "`prowess instructions undo` takes it back.")
        ));
        Outcome::ok(data(true))
    }

    fn undo_instructions(
        &self,
        context: &ScopeContext,
        change: Option<u64>,
        approval: &ApprovalArgs,
    ) -> Result<Outcome, Failure> {
        let changes = self.engine.instruction_changes(context)?;
        let wanted = |id| changes.iter().find(|one| Some(one.id) == id);
        let last = changes.first().map(|one| one.id);
        let Some(one) = wanted(change.or(last)) else {
            let what = "there is no such change to an instructions file here";
            return Err(Failure::new("history", what));
        };
        self.ui.say(format!(
            "Puts back what was there before change {}: {}",
            one.id,
            clean(&one.files.join(", "))
        ));
        if approval.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            return Outcome::ok(json!({ "change": one, "applied": false }));
        }
        self.ui.confirm("Go ahead?", approval.yes)?;
        self.engine.undo_instructions(context, one.id)?;
        self.ui.say(paint(GREEN, "Done."));
        Outcome::ok(json!({ "change": one, "applied": true }))
    }
}

fn name(agent: &str) -> &str {
    find(agent).map_or(agent, |agent| agent.name)
}

fn names(agents: &[&str]) -> String {
    let names: Vec<_> = agents.iter().map(|agent| name(agent)).collect();
    names.join(", ")
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Finding things among what is installed: a search inside the files, and the
//! user's own favourites, tags and notes.

use super::App;
use super::sets::describe;
use crate::args::LabelArgs;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, clean, paint};
use prowess_engine::{Label, Member, Place};
use serde_json::{Value, json};
use std::collections::BTreeSet;

impl App<'_> {
    pub fn grep(&self, words: &[String], global: bool) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        let found = self.engine.search_installed(&context, words)?;
        for one in &found {
            let what = match &one.place {
                Place::Thing(member) => describe(member),
                Place::Instructions { instructions } => {
                    format!("instructions {}", clean(instructions))
                }
                // These are not installed, and have a search of their own.
                Place::Kept { .. } | Place::Hook { .. } | Place::StartUp { .. } => continue,
            };
            self.ui.data(paint(BOLD, what));
            for line in &one.lines {
                let at = match (line.file.as_str(), line.line) {
                    (_, 0) => String::new(),
                    ("", number) => format!("{number}: "),
                    (file, number) => format!("{}:{number}: ", clean(file)),
                };
                self.ui
                    .data(format!("  {}{}", paint(DIM, at), clean(&line.text)));
            }
            if one.more > 0 {
                self.ui
                    .data(paint(DIM, format!("  and {} more lines", one.more)));
            }
        }
        if found.is_empty() {
            self.ui
                .say("Nothing installed here has all of these words.");
        }
        Outcome::ok(json!({ "found": found }))
    }

    pub fn label(&self, args: &LabelArgs) -> Result<Outcome, Failure> {
        let labels = self.engine.labels()?;
        let named = &args.members;
        if named.skills.is_empty() && named.servers.is_empty() && named.plugins.is_empty() {
            if args.says_something() {
                let hint = "name what it is about, as in --skills pdf or --servers linear";
                return Err(Failure::usage("nothing to label").hint(hint));
            }
            let wanted = |label: &Label| args.tagged.iter().all(|tag| label.tags.contains(tag));
            let labels: Vec<_> = labels.iter().filter(|(_, label)| wanted(label)).collect();
            for (member, label) in &labels {
                self.show_label(member, label);
            }
            if labels.is_empty() {
                self.ui.say(
                    "None yet. `prowess label --skills <name> --favourite --tag <tag>` makes one.",
                );
            }
            let labels: Vec<Value> = labels.iter().map(|(m, l)| document(m, l)).collect();
            return Outcome::ok(json!({ "labels": labels }));
        }
        let context = self.scope(args.global)?;
        let mut here: BTreeSet<Member> = labels.keys().cloned().collect();
        let choices = self.engine.set_choices(&context)?.into_iter();
        here.extend(choices.map(|one| one.member));
        let foreign = context.inventory()?.unmanaged.into_iter();
        here.extend(foreign.map(|skill| Member::Skill { name: skill.name }));
        let mut changed = Vec::new();
        for member in Self::members(&here, named)? {
            let mut label = labels.get(&member).cloned().unwrap_or_default();
            if args.says_something() {
                label.favourite = args.favourite || (label.favourite && !args.no_favourite);
                label.tags.extend(args.tag.iter().cloned());
                let gone = |tag: &String| args.untag.iter().any(|one| one.trim() == tag);
                label.tags.retain(|tag| !gone(tag));
                if let Some(note) = &args.note {
                    label.note.clone_from(note);
                }
                label = self.engine.set_label(member.clone(), label)?;
            }
            self.show_label(&member, &label);
            changed.push(document(&member, &label));
        }
        Outcome::ok(json!({ "labels": changed }))
    }

    fn show_label(&self, member: &Member, label: &Label) {
        let star = if label.favourite { "* " } else { "  " };
        let tags = clean(&label.tags.join(", "));
        let line = format!("{star}{}  {}", describe(member), paint(DIM, tags));
        self.ui.data(line.trim_end());
        for line in label.note.lines() {
            self.ui.data(format!("    {}", clean(line)));
        }
    }
}

fn document(member: &Member, label: &Label) -> Value {
    json!({ "thing": member, "label": label })
}

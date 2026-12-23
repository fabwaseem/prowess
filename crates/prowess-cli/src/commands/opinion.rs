// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Asking a model for its opinion.

use super::App;
use crate::args::{OpinionArgs, ScopeArg};
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, clean, paint};
use prowess_engine::{Model, Topic, Verdict};
use serde_json::json;

impl App<'_> {
    pub(super) fn opinion(&self, args: &OpinionArgs) -> Result<Outcome, Failure> {
        let models = self.engine.models();
        let Some(name) = &args.name else {
            for model in &models {
                let place = if model.local {
                    "on this computer"
                } else {
                    "online"
                };
                self.ui.data(format!(
                    "{}  {} ({place})",
                    clean(&model.id),
                    clean(&model.name)
                ));
            }
            if models.is_empty() {
                self.ui.say(
                    "Nobody can be asked here. Install Claude Code, or start Ollama with a model.",
                );
            }
            return Outcome::ok(json!({ "models": models }));
        };
        let model = self.choose_model(models, args.with.as_deref())?;
        let ScopeArg { global } = args.scope;
        let question = if args.server {
            let context = self.scope(global)?;
            let plan = self
                .engine
                .plan_trial(&context, name, args.agent.as_deref(), None)?;
            let subject = Topic::Server(name, &plan.link);
            self.engine.question(subject, model)?
        } else if args.plugin {
            let plugin = self.find_plugin(name, args.agent.as_deref())?;
            self.engine.question(Topic::Plugin(&plugin), model)?
        } else {
            let context = self.scope(global)?;
            self.engine.question(Topic::Skill(&context, name), model)?
        };
        let place = if question.model.local {
            "It stays on this computer"
        } else {
            "It goes online, to the company behind it, and counts towards your use"
        };
        self.ui.say(format!(
            "{} would read {} KB of {}: {}.",
            paint(BOLD, clean(&question.model.name)),
            question.size.div_ceil(1000),
            clean(name),
            clean(&question.files.join(", "))
        ));
        self.ui.say(format!("{place}."));
        if !question.left_out.is_empty() {
            self.ui.warn(format!(
                "not read, as it is no text or too much: {}",
                clean(&question.left_out.join(", "))
            ));
        }
        self.ui
            .confirm("Ask it?", args.yes)
            .map_err(|failure| match failure.code {
                "approval-needed" => failure.hint("read what would be sent, then add --yes"),
                _ => failure,
            })?;
        self.ui.progress("Waiting for its answer…");
        let opinion = self.engine.opinion(&question)?;
        let verdict = match opinion.verdict {
            Verdict::Nothing => "It sees nothing suspicious.",
            Verdict::Unsure => "It is not sure.",
            Verdict::Suspicious => "It finds this suspicious.",
        };
        self.ui.data(paint(BOLD, verdict));
        self.ui.data(clean(&opinion.summary));
        for point in &opinion.points {
            self.ui
                .data(format!("  {}: {}", clean(&point.file), clean(&point.text)));
        }
        self.ui.say("This is an opinion. A model can be wrong, and what it reads can be written to fool it.");
        Outcome::ok(json!({ "question": question, "opinion": opinion }))
    }

    fn choose_model(&self, models: Vec<Model>, wanted: Option<&str>) -> Result<Model, Failure> {
        let known: Vec<String> = models.iter().map(|model| model.id.clone()).collect();
        let mut fits = models
            .into_iter()
            .filter(|model| wanted.is_none_or(|wanted| model.id == wanted));
        match (fits.next(), fits.next()) {
            (Some(model), None) => Ok(model),
            (None, _) => Err(Failure::new("not-found", "there is no such model here")
                .hint("`prowess opinion` lists who can be asked")),
            (Some(_), Some(_)) => Err(Failure::new("choice-needed", "several can be asked")
                .hint(format!("choose with --with: {}", known.join(", ")))),
        }
    }
}

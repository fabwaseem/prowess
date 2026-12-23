// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Answering what agents suggested through `prowess mcp`.

use super::App;
use crate::args::{AddServer, ApprovalArgs, ChangeArgs, ScopeArg, SuggestionCommand};
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, clean, paint, path};
use prowess_agents::find;
use prowess_engine::{Selection, Suggestion, WishKind};
use prowess_plugins::Reach;
use prowess_source::{Origin, Requested, SourceSpec};
use serde_json::json;

impl App<'_> {
    pub fn suggestions(&self, command: Option<SuggestionCommand>) -> Result<Outcome, Failure> {
        match command {
            None => self.list_suggestions(),
            Some(SuggestionCommand::Accept {
                id,
                agent,
                yes,
                dry_run,
            }) => self.accept(&id, &agent, yes, dry_run),
            Some(SuggestionCommand::Dismiss { id }) => {
                self.engine.dismiss(&id)?;
                self.ui.say("Dismissed.");
                Outcome::ok(json!({ "id": id }))
            }
        }
    }

    fn list_suggestions(&self) -> Result<Outcome, Failure> {
        let waiting = self.engine.suggestions()?;
        if waiting.is_empty() {
            self.ui.say("No suggestions are waiting.");
        }
        for suggestion in &waiting {
            let source = &suggestion.source;
            let source = source.strip_prefix("github:").unwrap_or(source);
            let place = suggestion.project.as_deref();
            let source = match suggestion.kind {
                WishKind::Skill => source.into(),
                WishKind::Server => "MCP server from the official registry".into(),
                WishKind::Plugin => {
                    let agent = suggestion.agent.as_deref().unwrap_or_default();
                    format!(
                        "plugin for {}",
                        find(agent).map_or(agent, |agent| agent.name)
                    )
                }
            };
            self.ui.data(format!(
                "{} {} {}",
                paint(DIM, &suggestion.id),
                paint(BOLD, clean(&suggestion.name)),
                paint(DIM, clean(&source))
            ));
            self.ui
                .data(format!("  {}", clean(&suggestion.description)));
            self.ui
                .data(format!("  The agent says: {}", clean(&suggestion.reason)));
            self.ui.data(format!(
                "  For {}",
                place.map_or("your user account".into(), path)
            ));
        }
        if !waiting.is_empty() {
            self.ui.say(
                "`prowess suggestions accept <id>` shows the plan and asks before it installs.",
            );
        }
        Outcome::ok(json!({ "suggestions": waiting }))
    }

    /// A server or a plugin, exactly as if the person had asked for it.
    fn accept_other(
        &self,
        wish: &Suggestion,
        agents: &[String],
        yes: bool,
        dry_run: bool,
    ) -> Result<Outcome, Failure> {
        if wish.kind == WishKind::Plugin {
            let approval = ApprovalArgs { yes, dry_run };
            return self.install_plugin(
                &wish.name,
                wish.agent.as_deref(),
                Reach::User,
                &approval,
                false,
            );
        }
        let context = self.engine.place_of(wish)?;
        let args = AddServer {
            what: wish.name.clone(),
            agent: agents.to_vec(),
            change: ChangeArgs {
                scope: ScopeArg {
                    global: wish.project.is_none(),
                },
                yes,
                dry_run,
                force: false,
            },
            option: 1,
            ..AddServer::default()
        };
        self.add_server_to(&context, &args)
    }

    fn accept(
        &self,
        id: &str,
        agents: &[String],
        yes: bool,
        dry_run: bool,
    ) -> Result<Outcome, Failure> {
        let suggestion = self.engine.suggestion(id)?;
        if suggestion.kind != WishKind::Skill {
            let done = self.accept_other(&suggestion, agents, yes, dry_run)?;
            // It may be there under another name.
            if done.exit == 0 && !dry_run {
                drop(self.engine.dismiss(&suggestion.id));
            }
            return Ok(done);
        }
        let context = self.repaired(self.engine.place_of(&suggestion)?)?;
        let agents = self.choose_agents(agents, &context)?;
        let spec = SourceSpec {
            origin: Origin::from_id(&suggestion.source, &context.base)?,
            skill: None,
            requested: Requested::Default,
        };
        self.ui
            .progress(format!("Fetching {}…", clean(&suggestion.source)));
        let fetched = self.engine.fetch(&spec, &context.base)?;
        let chosen = fetched.select(&Selection::Named(vec![suggestion.place().into()]))?;
        let plan = self
            .engine
            .plan_install(&context, &fetched, &chosen, &agents, false)?;
        let change = ChangeArgs {
            scope: ScopeArg {
                global: suggestion.project.is_none(),
            },
            yes,
            dry_run,
            force: false,
        };
        // A critical finding needs `prowess install --allow-critical`.
        self.carry_out(&context, plan, &change, yes, false)
    }
}

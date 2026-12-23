// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

mod author;
mod bom;
mod change;
mod check;
mod cost;
mod discover;
mod hooks;
mod instructions;
mod kept;
mod keys;
mod labels;
mod look;
mod mcp;
mod migrate;
mod opinion;
#[cfg(windows)]
mod path;
mod plugins;
mod policy;
mod project;
mod publish;
mod servers;
mod sets;
mod setup;
mod skill_test;
mod sources;
mod start;
mod suggestions;
mod trial;

use crate::args::{Cli, Command};
use crate::failure::{Failure, Outcome};
use crate::ui::Ui;
use clap::CommandFactory;
use prowess_engine::{Engine, EngineError, ScopeContext, find_project_root};
use std::path::{Path, PathBuf};

/// What every command needs.
pub struct App<'a> {
    pub ui: &'a Ui,
    pub engine: Engine,
    pub cwd: PathBuf,
}

pub fn run(command: Command, ui: &Ui) -> Result<Outcome, Failure> {
    if let Command::Completions { shell } = command {
        clap_complete::generate(
            shell,
            &mut Cli::command(),
            "prowess",
            &mut std::io::stdout(),
        );
        return Outcome::ok(());
    }
    #[cfg(windows)]
    if let Command::Path { action } = command {
        return path::run(ui, action);
    }
    let app = App::new(ui)?;
    match command {
        Command::Start => app.first_look(),
        Command::Report => app.report(),
        Command::Set { command, global } => app.sets(command, global),
        Command::Hooks { scope } => app.hooks(scope.global),
        Command::Memories { global } => app.memories(global),
        Command::Test(args) => app.test_skill(&args),
        Command::Publish(args) => app.publish(&args),
        Command::Opinion(args) => app.opinion(&args),
        Command::Traces { names } => app.traces(&names),
        Command::WithKeys {
            place,
            names,
            program,
        } => app.with_keys(&place, &names, &program),
        Command::Bom {
            format,
            out,
            global,
        } => app.bom(format, out.as_deref(), global),
        Command::Grep { words, global } => app.grep(&words, global),
        Command::Label(args) => app.label(&args),
        Command::Setup { command } => app.setup(command),
        Command::Instructions { command, global } => app.instructions(command, global),
        Command::Init { agent, import } => app.init(&agent, import),
        Command::Install(args) => app.install(args),
        Command::Adopt {
            names,
            change,
            deep,
            allow_critical,
        } => app.adopt(&names, &change, deep, allow_critical),
        Command::Migrate {
            from,
            to,
            change,
            allow_critical,
        } => app.migrate(&from, &to, &change, allow_critical),
        Command::Give {
            names,
            agent,
            change,
            allow_critical,
        } => app.give(&names, &agent, &change, allow_critical),
        Command::Disable { names, change } => app.disable(&names, &change),
        Command::Enable {
            names,
            change,
            allow_critical,
        } => app.enable(&names, &change, allow_critical),
        Command::Remove {
            names,
            all_copies,
            with_servers,
            change,
        } => app.remove(&names, all_copies, with_servers, &change),
        Command::Update {
            names,
            change,
            allow_critical,
        } => app.update(&names, &change, allow_critical),
        Command::Outdated { names, scope } => app.outdated(&names, scope.global),
        Command::List { scope } => app.list(scope.global),
        Command::Info { name, scope } => app.info(&name, scope.global),
        Command::Inspect { source } => app.inspect(&source),
        Command::Status {
            recursive: true, ..
        } => app.in_projects(|context| app.status_of(context)),
        Command::Status { scope, .. } => app.status_of(&app.scope(scope.global)?),
        Command::Policy {
            recursive: true, ..
        } => app.in_projects(|context| app.policy(context)),
        Command::Policy { scope, .. } => app.policy(&app.scope(scope.global)?),
        Command::Tree { scope } => app.tree(scope.global),
        Command::Why { name, scope } => app.why(&name, scope.global),
        Command::Audit {
            target,
            fail_on,
            sarif,
            scope,
        } => app.audit(
            target.as_deref(),
            fail_on.into(),
            sarif.as_deref(),
            scope.global,
        ),
        Command::Validate { paths } => app.validate(&paths),
        Command::Rollback { id, change } => app.rollback(id, &change),
        Command::History { scope } => app.history(scope.global),
        Command::Doctor { fix, yes } => app.doctor(fix, yes),
        Command::Agents {
            command: Some(command),
            ..
        } => app.own_agent(command),
        Command::Agents {
            command: None,
            set_default,
            clear_default,
            project,
        } => app.agents(&set_default, clear_default, project),
        Command::Context { agent, all, scope } => {
            app.context_cost(&app.scope(scope.global)?, &agent, all)
        }
        Command::Discover {
            words,
            only,
            trending,
            limit,
        } => app.discover(&words, &only, trending, limit),
        Command::Search { words, limit } => app.search(&words, limit),
        Command::Popular { words, limit } => app.popular(&words, limit),
        Command::Recommend { limit } => app.recommend(limit),
        Command::Source(command) => app.source(command),
        Command::Clean { backups, yes } => app.clean(backups, yes),
        Command::Create {
            name,
            description,
            parent,
        } => app.create(&name, &description, &parent),
        Command::Pack { folder, out } => app.pack(&folder, &out),
        Command::Mcp => app.mcp(),
        Command::Server(command) => app.server(command),
        Command::Plugin(command) => app.plugin(command),
        Command::Suggestions { command } => app.suggestions(command),
        #[cfg(windows)]
        Command::Path { .. } => unreachable!("handled above"),
        Command::Completions { .. } => unreachable!("handled above"),
    }
}

impl<'a> App<'a> {
    fn new(ui: &'a Ui) -> Result<Self, Failure> {
        let cwd = std::env::current_dir().map_err(|error| {
            Failure::new("io", format!("could not find the current folder: {error}"))
        })?;
        let engine = Engine::from_environment(&cwd)
            .ok_or_else(|| Failure::new("io", "could not find your home folder"))?;
        Ok(Self { ui, engine, cwd })
    }

    /// The project or user scope, with any interrupted change repaired.
    fn scope(&self, global: bool) -> Result<ScopeContext, Failure> {
        if global {
            return self.repaired(self.engine.user());
        }
        self.project_at(&find_project_root(
            &self.cwd,
            &self.engine.environment().home,
        ))
    }

    fn project_at(&self, root: &Path) -> Result<ScopeContext, Failure> {
        self.repaired(self.engine.project(root)?)
    }

    fn repaired(&self, context: ScopeContext) -> Result<ScopeContext, Failure> {
        if self.engine.recover(&context)? {
            self.ui
                .warn("the last change had been interrupted and was repaired");
        }
        Ok(context)
    }

    /// The user scope, and the project unless this is the home folder.
    fn scopes(&self, global: bool) -> Result<Vec<ScopeContext>, Failure> {
        let mut scopes = Vec::new();
        if !global {
            let root = find_project_root(&self.cwd, &self.engine.environment().home);
            match self.engine.project(&root) {
                Ok(project) => scopes.push(project),
                Err(EngineError::ProjectIsHome) => {}
                Err(error) => return Err(error.into()),
            }
        }
        scopes.push(self.engine.user());
        Ok(scopes)
    }
}

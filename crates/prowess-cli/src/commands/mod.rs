mod change;
mod check;
mod look;
mod policy;
mod project;
mod sources;

use crate::args::{Cli, Command};
use crate::failure::{Failure, Outcome};
use crate::ui::Ui;
use clap::CommandFactory;
use prowess_agents::Environment;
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
    let app = App::new(ui)?;
    match command {
        Command::Init { agent } => app.init(&agent),
        Command::Install(args) => app.install(args),
        Command::Adopt {
            names,
            change,
            deep,
            allow_critical,
        } => app.adopt(&names, &change, deep, allow_critical),
        Command::Disable { names, change } => app.disable(&names, &change),
        Command::Enable {
            names,
            change,
            allow_critical,
        } => app.enable(&names, &change, allow_critical),
        Command::Remove { names, change } => app.remove(&names, &change),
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
        Command::Doctor => app.doctor(),
        Command::Agents {
            set_default,
            clear_default,
            project,
        } => app.agents(&set_default, clear_default, project),
        Command::Search { words, limit } => app.search(&words, limit),
        Command::Recommend { limit } => app.recommend(limit),
        Command::Source(command) => app.source(command),
        Command::Clean { backups, yes } => app.clean(backups, yes),
        Command::Completions { .. } => unreachable!("handled above"),
    }
}

impl<'a> App<'a> {
    fn new(ui: &'a Ui) -> Result<Self, Failure> {
        let variable = |name| std::env::var_os(name).filter(|value| !value.is_empty());
        let home = std::env::home_dir()
            .filter(|home| home.is_absolute())
            .ok_or_else(|| Failure::new("io", "could not find your home folder"))?;
        let cwd = std::env::current_dir().map_err(|error| {
            Failure::new("io", format!("could not find the current folder: {error}"))
        })?;
        // A relative value would mean a different place for each folder.
        let state =
            variable("PROWESS_HOME").map_or_else(|| home.join(".prowess"), |path| cwd.join(path));
        let env = Environment {
            home,
            claude_config_dir: variable("CLAUDE_CONFIG_DIR").map(PathBuf::from),
            path: std::env::var_os("PATH")
                .map(|path| std::env::split_paths(&path).collect())
                .unwrap_or_default(),
        };
        let engine = Engine::new(state, env);
        let engine = match variable("PROWESS_POLICY") {
            Some(path) => engine.with_policy(cwd.join(path)),
            None => engine,
        };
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

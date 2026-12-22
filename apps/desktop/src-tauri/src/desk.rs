//! Everything the window can ask for. No decision about skills is made here:
//! each call goes to the engine, the same one the command line uses.

use crate::view::{
    AgentRow, Change, Condition, Health, Offer, Overview, PlanView, Request, SkillRow, Source,
};
use prowess_agents::{Agent, detect, find};
use prowess_engine::{Catalog, Engine, EngineError, Plan, ScopeContext, Selection, TargetState};
use prowess_source::{Origin, SourceSpec};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

const RESULTS: usize = 50;

pub struct Desk {
    engine: Engine,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    project: Option<PathBuf>,
    last_id: u32,
    /// At most one, and only until it is applied or replaced. It keeps the
    /// place it was made for, in case another project is opened meanwhile.
    pending: Option<(u32, Plan, ScopeContext)>,
}

type Answer<T> = Result<T, String>;

/// The message, and what to do about it if that is known.
fn say(error: impl Into<EngineError>) -> String {
    let error = error.into();
    match error.hint() {
        // Hints name commands, which would confuse someone in a window.
        Some(hint) if !hint.contains('`') => format!("{error}. {hint}"),
        _ => error.to_string(),
    }
}

impl Desk {
    pub fn new(engine: Engine) -> Self {
        Self {
            engine,
            state: Mutex::default(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // A panic elsewhere leaves nothing half done in here.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn context(&self) -> Answer<ScopeContext> {
        let project = self.state().project.clone();
        let context = match project {
            Some(root) => self.engine.project(&root).map_err(say)?,
            None => self.engine.user(),
        };
        self.engine.recover(&context).map_err(say)?;
        Ok(context)
    }

    pub fn open(&self, project: Option<PathBuf>) -> Answer<()> {
        if let Some(root) = &project {
            self.engine.project(root).map_err(say)?;
        }
        let mut state = self.state();
        state.project = project;
        state.pending = None;
        Ok(())
    }

    pub fn overview(&self) -> Answer<Overview> {
        let context = self.context()?;
        let inventory = context.inventory().map_err(say)?;
        let lock = context.lockfile().map_err(say)?;
        let mut conditions: BTreeMap<String, Condition> = BTreeMap::new();
        for target in context.status().map_err(say)? {
            let condition = match target.state {
                TargetState::Ok => continue,
                TargetState::Missing => Condition::Missing,
                TargetState::Edited | TargetState::Link | TargetState::Unreadable => {
                    Condition::Edited
                }
            };
            conditions.entry(target.name).or_insert(condition);
        }
        let mut skills: Vec<SkillRow> = Vec::new();
        for skill in &inventory.installed {
            let entry = &skill.entry;
            let condition = if entry.disabled.is_empty() {
                conditions.get(&entry.name).copied()
            } else {
                Some(Condition::Disabled)
            };
            let reasons = lock.reasons(&entry.name).into_iter();
            skills.push(SkillRow {
                name: entry.name.clone(),
                source: Some(entry.source.clone()),
                version: SkillRow::version_of(entry),
                condition: condition.unwrap_or(Condition::Fine),
                visible_to: skill.visible_to.iter().map(ToString::to_string).collect(),
                needed_by: reasons.filter_map(|mut r| r.path.pop()).collect(),
            });
        }
        let mut others: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for skill in &inventory.unmanaged {
            others.entry(&skill.name).or_default().push(&skill.dir);
        }
        let detections = detect(self.engine.environment());
        for (name, dirs) in others {
            let reads = |agent: &Agent| agent.dirs(context.scope).iter().any(|d| dirs.contains(d));
            let agents = detections.iter().map(|detection| detection.agent);
            skills.push(SkillRow {
                name: name.into(),
                source: None,
                version: None,
                condition: Condition::Unmanaged,
                visible_to: agents.filter(|a| reads(a)).map(|a| a.id.into()).collect(),
                needed_by: Vec::new(),
            });
        }
        skills.sort_by(|a, b| a.name.cmp(&b.name));
        let agent = |detection: &prowess_agents::Detection| AgentRow {
            id: detection.agent.id.into(),
            name: detection.agent.name.into(),
            found: detection.found(),
        };
        Ok(Overview {
            project: self.state().project.as_deref().map(display),
            agents: detections.iter().map(agent).collect(),
            skills,
            history: context
                .history()
                .map_err(say)?
                .iter()
                .map(Change::from)
                .collect(),
        })
    }

    pub fn health(&self) -> Answer<Vec<Health>> {
        let mut contexts = vec![self.engine.user()];
        if self.state().project.is_some() {
            contexts.push(self.context()?);
        }
        let checks = self.engine.doctor(&contexts);
        Ok(checks.iter().map(Health::from).collect())
    }

    fn catalog(&self) -> Answer<Catalog> {
        Catalog::open(&self.engine.catalog_path()).map_err(say)
    }

    pub fn sources(&self) -> Answer<Vec<Source>> {
        let sources = self.catalog()?.sources().map_err(say)?;
        Ok(sources.into_iter().map(Source::from).collect())
    }

    pub fn search(&self, text: &str) -> Answer<Vec<Offer>> {
        let hits = self.catalog()?.search(text, RESULTS).map_err(say)?;
        Ok(hits.into_iter().map(Offer::from).collect())
    }

    /// Lists what a source has, and remembers it for the search.
    pub fn look_at(&self, source: &str) -> Answer<Vec<Offer>> {
        let mut spec = remote(source)?;
        spec.skill = None;
        let id = spec.origin.id();
        let fetched = self.engine.fetch(&spec, Path::new("")).map_err(say)?;
        let offered = fetched.offered();
        if offered.is_empty() {
            return Err(say(EngineError::NoSkills(id)));
        }
        let revision = fetched.revision().unwrap_or_default();
        self.catalog()?.put(&id, revision, &offered).map_err(say)?;
        let offers = offered.iter().filter_map(|candidate| {
            Some(Offer {
                name: candidate.name()?.into(),
                description: candidate.description()?.into(),
                source: id.clone(),
                path: candidate.path.clone(),
            })
        });
        Ok(offers.collect())
    }

    pub fn forget_source(&self, source: &str) -> Answer<()> {
        self.catalog()?.remove(source).map_err(say)
    }

    /// Works out what would happen. Nothing changes until `apply`.
    pub fn plan(&self, request: Request) -> Answer<PlanView> {
        let context = self.context()?;
        let engine = &self.engine;
        let plan = match request {
            Request::Install {
                source,
                skills,
                agents,
            } => {
                let spec = remote(&source)?;
                let agents = if agents.is_empty() {
                    engine.agents_for(&context).map_err(say)?
                } else {
                    let known = agents.iter().map(|id| find(id));
                    known
                        .collect::<Option<Vec<_>>>()
                        .ok_or("one of the agents is not supported")?
                };
                let fetched = engine.fetch(&spec, &context.base).map_err(say)?;
                let chosen = fetched.select(&Selection::Named(skills)).map_err(say)?;
                engine.plan_install(&context, &fetched, &chosen, &agents, false)
            }
            Request::Update { names } => {
                let checks = engine.check_updates(&context, &names).map_err(say)?;
                let failed = checks.iter().find_map(|check| match &check.state {
                    prowess_engine::UpdateState::Failed { error } => Some((&check.name, error)),
                    _ => None,
                });
                if let Some((name, error)) = failed {
                    return Err(format!("could not check {name}: {error}"));
                }
                engine.plan_update(&context, &checks, false)
            }
            Request::Remove { names } => engine.plan_remove(&context, &names, false),
            Request::Enable { names } => engine.plan_enable(&context, &names, false),
            Request::Disable { names } => engine.plan_disable(&context, &names, false),
            Request::Undo => engine.plan_rollback(&context, None, false),
        }
        .map_err(say)?;
        let mut state = self.state();
        state.last_id += 1;
        let view = PlanView::new(state.last_id, &plan);
        state.pending = Some((state.last_id, plan, context));
        Ok(view)
    }

    pub fn apply(&self, id: u32, allow_critical: bool) -> Answer<()> {
        let pending = self.state().pending.take_if(|(pending, ..)| *pending == id);
        let (_, plan, context) = pending.ok_or("this plan is no longer current; make a new one")?;
        plan.apply(&context, allow_critical).map_err(say)?;
        Ok(())
    }

    pub fn discard(&self) {
        self.state().pending = None;
    }
}

fn display(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).into()
}

/// The window can be given only addresses, never folders on this computer.
fn remote(source: &str) -> Answer<SourceSpec> {
    let spec = SourceSpec::parse(source).map_err(say)?;
    if matches!(spec.origin, Origin::Local(_)) {
        return Err("folders can only be installed from the command line".into());
    }
    Ok(spec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_agents::Environment;
    use std::process::Command;

    struct World {
        dir: tempfile::TempDir,
        desk: Desk,
    }

    impl World {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let at = |rel: &str| dir.path().join(rel);
            for sub in ["home/.claude", "project/.git", "repo/a", "repo/bad"] {
                std::fs::create_dir_all(at(sub)).unwrap();
            }
            let skill = |name: &str, body: &str| {
                let text = format!("---\nname: {name}\ndescription: Does it.\n---\n{body}\n");
                std::fs::write(at(&format!("repo/{name}/SKILL.md")), text).unwrap();
            };
            skill("a", "one");
            // Hidden text in tag characters is a critical finding.
            skill(
                "bad",
                "\u{e0049}\u{e0067}\u{e006e}\u{e006f}\u{e0072}\u{e0065}",
            );
            for args in [
                &["init", "-q", "-b", "main"][..],
                &["add", "-A"],
                &["commit", "-qm", "c"],
            ] {
                let run = Command::new("git")
                    .current_dir(at("repo"))
                    .args(["-c", "user.name=t", "-c", "user.email=t@t.invalid"])
                    .args(["-c", "commit.gpgsign=false"])
                    .args(args)
                    .status();
                assert!(run.unwrap().success());
            }
            let env = Environment {
                home: at("home"),
                ..Environment::default()
            };
            let desk = Desk::new(Engine::new(at("state"), env));
            desk.open(Some(at("project"))).unwrap();
            Self { dir, desk }
        }

        fn install(&self, skill: &str) -> Answer<PlanView> {
            let repo = self.dir.path().join("repo");
            let repo = repo.to_string_lossy().replace('\\', "/");
            self.desk.plan(Request::Install {
                source: format!("file:///{}", repo.trim_start_matches('/')),
                skills: vec![skill.into()],
                agents: vec!["claude-code".into()],
            })
        }

        fn names(&self) -> Vec<(String, Condition)> {
            let skills = self.desk.overview().unwrap().skills;
            skills.into_iter().map(|s| (s.name, s.condition)).collect()
        }
    }

    #[test]
    fn nothing_happens_before_the_plan_is_applied() {
        let world = World::new();
        let plan = world.install("a").unwrap();
        assert_eq!(plan.items[0].action, "install");
        assert!(world.names().is_empty());
        world.desk.apply(plan.id, false).unwrap();
        assert_eq!(world.names(), [("a".into(), Condition::Fine)]);
        assert!(world.desk.apply(plan.id, false).is_err(), "only once");

        let names = vec!["a".to_string()];
        let plan = world.desk.plan(Request::Disable { names }).unwrap();
        world.desk.apply(plan.id, false).unwrap();
        assert_eq!(world.names(), [("a".into(), Condition::Disabled)]);
        let plan = world.desk.plan(Request::Undo).unwrap();
        world.desk.apply(plan.id, false).unwrap();
        assert_eq!(world.names(), [("a".into(), Condition::Fine)]);
    }

    #[test]
    fn an_old_plan_cannot_be_applied() {
        let world = World::new();
        let old = world.install("a").unwrap();
        let new = world.install("bad").unwrap();
        assert!(world.desk.apply(old.id, true).is_err());
        assert_eq!(new.critical, ["bad"]);
        assert!(world.desk.apply(new.id, false).is_err());
        assert!(world.names().is_empty());
        let new = world.install("a").unwrap();
        world.desk.open(None).unwrap();
        assert!(world.desk.apply(new.id, false).is_err());
    }

    #[test]
    fn folders_are_refused_and_others_skills_are_shown() {
        let world = World::new();
        assert!(world.desk.look_at("./repo").is_err());
        assert!(world.desk.look_at("C:/Windows").is_err());
        let dir = world.dir.path().join("project/.claude/skills/mine");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), "x").unwrap();
        let skills = world.desk.overview().unwrap().skills;
        assert_eq!(skills[0].condition, Condition::Unmanaged);
        assert!(skills[0].visible_to.contains(&"claude-code".to_string()));
    }
}

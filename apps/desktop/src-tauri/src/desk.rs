//! Everything the window can ask for. No decision about skills is made here:
//! each call goes to the engine, the same one the command line uses.

use crate::view::{
    AgentRow, Change, Condition, Details, FileRow, FindingView, Health, Offer, Overview, PlanView,
    Request, Rules, SkillRow, Source, Update,
};
use prowess_agents::{Agent, Evidence, detect, find};
use prowess_audit::audit;
use prowess_core::{SKILL_FILE, Skill};
use prowess_engine::{Catalog, Engine, EngineError, Plan, ScopeContext, Selection, TargetState};
use prowess_source::{Origin, SourceSpec};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

const RESULTS: usize = 60;
const LONGEST_FILE: usize = 200_000;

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
            tested: detection.agent.evidence == Evidence::Tested,
            program: detection.executable.as_deref().map(display),
            settings: detection.config.as_deref().map(display),
            folders: strings(detection.agent.dirs(context.scope)),
        };
        Ok(Overview {
            project: self.state().project.as_deref().map(display),
            agents: detections.iter().map(agent).collect(),
            default_agents: {
                let agents = self.engine.agents_for(&context).map_err(say)?;
                agents.iter().map(|agent| agent.id.into()).collect()
            },
            skills,
            history: context
                .history()
                .map_err(say)?
                .iter()
                .map(Change::from)
                .collect(),
        })
    }

    pub fn details(&self, name: &str) -> Answer<Details> {
        let context = self.context()?;
        let lock = context.lockfile().map_err(say)?;
        let entry = lock.skills.get(name);
        let (folder, files) = match context.installed_files(name) {
            Ok((folder, files)) => (Some(display(&folder)), Some(files)),
            // Its files are put away, but the rest is still known.
            Err(EngineError::Disabled(_)) => (None, None),
            Err(error) => return Err(say(error)),
        };
        let text = files.as_ref().and_then(|files| files.get(SKILL_FILE));
        let skill = text.and_then(|file| Skill::parse(&file.bytes).ok());
        let field = |key: &str| skill.as_ref().and_then(|skill| skill.text_field(key));
        let findings = files.as_ref().map(audit).unwrap_or_default();
        let rows = files.iter().flat_map(|files| files.iter());
        Ok(Details {
            description: skill.as_ref().map(|skill| visible(&skill.description)),
            license: field("license"),
            requires: field("compatibility"),
            allowed_tools: field("allowed-tools"),
            follows: entry.and_then(|entry| entry.requested.clone()),
            commit: entry.and_then(|entry| entry.revision.clone()),
            folder,
            files: rows
                .map(|(path, file)| FileRow {
                    path: path.into(),
                    bytes: file.bytes.len() as u64,
                })
                .collect(),
            findings: findings.iter().map(FindingView::from).collect(),
        })
    }

    /// One file of a skill. `path` is looked up among the skill's own files,
    /// so it cannot lead anywhere else.
    pub fn read_file(&self, name: &str, path: &str) -> Answer<String> {
        let (_, files) = self.context()?.installed_files(name).map_err(say)?;
        let file = files
            .get(path)
            .ok_or("this file is not part of the skill")?;
        let text = std::str::from_utf8(&file.bytes).map_err(|_| "this is not a text file")?;
        if text.len() > LONGEST_FILE {
            return Err("this file is too long to show here".into());
        }
        Ok(visible(text))
    }

    /// Asks the sources what is new. Changes nothing.
    pub fn updates(&self) -> Answer<Vec<Update>> {
        let context = self.context()?;
        let checks = self.engine.check_updates(&context, &[]).map_err(say)?;
        Ok(checks.iter().filter_map(Update::new).collect())
    }

    pub fn rules(&self) -> Answer<Rules> {
        let context = self.context()?;
        let policies = context.policies().map_err(say)?;
        let mut broken = Vec::new();
        if !policies.is_empty() {
            for entry in context.lockfile().map_err(say)?.skills.values() {
                let findings = match context.installed_files(&entry.name) {
                    Ok((_, files)) => audit(&files),
                    // Nothing to read is nothing found; Health tells about it.
                    Err(EngineError::Disabled(_) | EngineError::NotInstalled(_)) => Vec::new(),
                    Err(error) => return Err(say(error)),
                };
                let found = policies.check(entry, &findings);
                broken.extend(found.iter().map(ToString::to_string));
            }
        }
        Ok(Rules {
            active: !policies.is_empty(),
            broken,
        })
    }

    /// Whom to install for from now on. None means those on this computer.
    pub fn choose_agents(&self, ids: &[String]) -> Answer<()> {
        self.engine.choose_agents(&known(ids)?).map_err(say)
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
                    known(&agents)?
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
            Request::Adopt { names } => engine.plan_adopt(&context, &names, false, false),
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

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

fn known(ids: &[String]) -> Answer<Vec<&'static Agent>> {
    let agents: Option<Vec<_>> = ids.iter().map(|id| find(id)).collect();
    agents.ok_or_else(|| "one of the agents is not supported".into())
}

/// Shows what a skill's author could have hidden: characters that take no
/// space or change the order of the text.
fn visible(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for c in text.chars() {
        let hidden = matches!(c,
            '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e0fff}');
        if hidden || (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) {
            shown += &format!("[U+{:04X}]", c as u32);
        } else {
            shown.push(c);
        }
    }
    shown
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

    fn git(repo: &Path, args: &[&str]) {
        let run = Command::new("git")
            .current_dir(repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@t.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .status();
        assert!(run.unwrap().success());
    }

    fn commit(repo: &Path) {
        git(repo, &["add", "-A"]);
        git(repo, &["commit", "-qm", "c"]);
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
            git(&at("repo"), &["init", "-q", "-b", "main"]);
            commit(&at("repo"));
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
    fn details_show_what_is_hidden_and_stay_inside_the_skill() {
        let world = World::new();
        let plan = world.install("bad").unwrap();
        world.desk.apply(plan.id, true).unwrap();
        let details = world.desk.details("bad").unwrap();
        assert_eq!(details.description.as_deref(), Some("Does it."));
        assert_eq!(details.files[0].path, "SKILL.md");
        assert!(details.findings.iter().any(|f| f.severity == "critical"));
        let text = world.desk.read_file("bad", "SKILL.md").unwrap();
        assert!(text.contains("[U+E0049]"), "{text}");
        for path in ["../../../prowess.lock", "../a/SKILL.md", "/etc/passwd"] {
            assert!(world.desk.read_file("bad", path).is_err());
        }
        assert!(world.desk.details("../bad").is_err());

        let names = vec!["bad".to_string()];
        let plan = world.desk.plan(Request::Disable { names }).unwrap();
        world.desk.apply(plan.id, true).unwrap();
        let details = world.desk.details("bad").unwrap();
        assert!(details.files.is_empty() && details.commit.is_some());
    }

    #[test]
    fn updates_policy_and_default_agents() {
        let world = World::new();
        let plan = world.install("a").unwrap();
        world.desk.apply(plan.id, false).unwrap();
        assert!(world.desk.updates().unwrap().is_empty());
        let repo = world.dir.path().join("repo");
        std::fs::write(
            repo.join("a/SKILL.md"),
            "---\nname: a\ndescription: New.\n---\ntwo\n",
        )
        .unwrap();
        commit(&repo);
        let updates = world.desk.updates().unwrap();
        assert!(updates[0].ready && updates[0].name == "a");

        assert!(!world.desk.rules().unwrap().active);
        let policy = "[policy]\nallow = [\"github:trusted/*\"]\n";
        std::fs::write(world.dir.path().join("project/prowess.toml"), policy).unwrap();
        let rules = world.desk.rules().unwrap();
        assert!(rules.active);
        assert_eq!(rules.broken.len(), 1, "{:?}", rules.broken);

        world.desk.choose_agents(&["codex".into()]).unwrap();
        assert_eq!(world.desk.overview().unwrap().default_agents, ["codex"]);
        assert!(world.desk.choose_agents(&["nobody".into()]).is_err());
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

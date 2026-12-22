use crate::desk::{Answer, Desk};
use crate::view::{Condition, PlanView, Request};
use prowess_agents::Environment;
use prowess_engine::Engine;
use std::path::Path;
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
        // An empty folder is no sign of an agent.
        std::fs::write(at("home/.claude/settings.json"), "{}").unwrap();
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

    fn source(&self) -> String {
        let repo = self.dir.path().join("repo");
        let repo = repo.to_string_lossy().replace('\\', "/");
        format!("file:///{}", repo.trim_start_matches('/'))
    }

    fn install(&self, skill: &str) -> Answer<PlanView> {
        self.desk.plan(Request::Install {
            source: self.source(),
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

#[test]
fn a_skill_can_be_inspected_and_scanned() {
    let world = World::new();
    let source = world.source();
    let details = world.desk.inspect(&source, "bad").unwrap();
    assert!(details.findings.iter().any(|f| f.severity == "critical"));
    assert!(
        world
            .desk
            .read_inspected("SKILL.md")
            .unwrap()
            .contains("[U+E0049]")
    );
    assert!(world.desk.read_inspected("../a/SKILL.md").is_err());
    assert!(world.names().is_empty(), "looking installs nothing");

    let plan = world.install("a").unwrap();
    world.desk.apply(plan.id, false).unwrap();
    let scanned = world.desk.scan().unwrap();
    assert_eq!(scanned.len(), 1);
    assert_eq!(scanned[0].description.as_deref(), Some("Does it."));
    assert!(world.desk.folder("a").unwrap().ends_with("a"));
    assert!(world.desk.folder("..").is_err());
}

#[test]
fn an_update_shows_what_changes() {
    let world = World::new();
    let plan = world.install("a").unwrap();
    world.desk.apply(plan.id, false).unwrap();
    let repo = world.dir.path().join("repo");
    let text = "---\nname: a\ndescription: Does it.\n---\ntwo\n";
    std::fs::write(repo.join("a/SKILL.md"), text).unwrap();
    commit(&repo);
    let names = vec!["a".to_string()];
    let plan = world.desk.plan(Request::Update { names }).unwrap();
    let lines = world.desk.compare(plan.id, "a", "SKILL.md").unwrap();
    let of = |kind: &str| -> Vec<&str> {
        let lines = lines.iter().filter(|line| line.kind == kind);
        lines.map(|line| line.text.as_str()).collect()
    };
    assert_eq!((of("removed"), of("added")), (vec!["one"], vec!["two"]));
    assert!(world.desk.compare(plan.id + 1, "a", "SKILL.md").is_err());
}

#[test]
fn a_skill_can_go_to_more_agents() {
    let world = World::new();
    let plan = world.install("a").unwrap();
    world.desk.apply(plan.id, false).unwrap();
    let plan = world.desk.plan(Request::Extend {
        name: "a".into(),
        agents: vec!["codex".into()],
    });
    world.desk.apply(plan.unwrap().id, false).unwrap();
    let skill = world.desk.overview().unwrap().skills.remove(0);
    for agent in ["claude-code", "codex"] {
        assert!(skill.visible_to.iter().any(|id| id == agent), "{agent}");
    }
}

#[test]
fn a_project_has_a_file_and_is_remembered() {
    let world = World::new();
    let plan = world.install("a").unwrap();
    world.desk.apply(plan.id, false).unwrap();
    assert!(!world.desk.project().unwrap().unwrap().exists);
    world.desk.start_project_file().unwrap();
    assert!(world.desk.start_project_file().is_err(), "never replaced");
    let project = world.desk.project().unwrap().unwrap();
    assert!(project.wanted[0].in_step && project.unlisted.is_empty());

    let names = vec!["a".to_string()];
    let file = std::fs::read(&project.file).unwrap();
    let plan = world.desk.plan(Request::Remove { names }).unwrap();
    world.desk.apply(plan.id, false).unwrap();
    std::fs::write(&project.file, file).unwrap();
    assert!(!world.desk.project().unwrap().unwrap().wanted[0].in_step);
    let plan = world.desk.plan(Request::Sync { prune: false }).unwrap();
    world.desk.apply(plan.id, false).unwrap();
    assert_eq!(world.names(), [("a".into(), Condition::Fine)]);

    world.desk.open(None).unwrap();
    assert!(world.desk.project().unwrap().is_none());
    let recent = world.desk.recent();
    assert_eq!(recent.len(), 1);
    world.desk.open_recent(&recent[0]).unwrap();
    let other = world.dir.path().to_string_lossy().into_owned();
    assert!(world.desk.open_recent(&other).is_err());
}

#[test]
fn what_the_catalogue_lists_can_be_used() {
    let world = World::new();
    world.desk.look_at(&world.source()).unwrap();
    let source = world.desk.sources().unwrap().remove(0).source;
    assert!(source.starts_with("git:"), "{source}");
    let offer = world.desk.look_at(&source).unwrap().remove(0);
    world.desk.inspect(&offer.source, &offer.path).unwrap();
    let plan = world.desk.plan(Request::Install {
        source: offer.source,
        skills: vec![offer.path],
        agents: vec!["claude-code".into()],
    });
    assert_eq!(plan.unwrap().items.len(), 1);
    assert!(world.desk.look_at("git:./repo").is_err());
}

#[test]
fn a_suggestion_opens_its_project_and_is_answered_by_installing() {
    let world = World::new();
    let source = world.source();
    world.desk.look_at(&source).unwrap();
    let hit = |name: &str| prowess_engine::Hit {
        name: name.into(),
        description: "Does it.".into(),
        source: format!("git:{source}"),
        path: name.into(),
    };
    let engine = &world.desk.engine;
    let project = engine.project(&world.dir.path().join("project")).unwrap();
    let id = engine.suggest(&project, hit("a"), "It helps.").unwrap().id;
    let other = engine.suggest(&engine.user(), hit("bad"), "x").unwrap().id;
    world.desk.open(None).unwrap();
    assert_eq!(world.desk.overview().unwrap().suggestions.len(), 2);

    let offer = world.desk.review(&id).unwrap();
    assert!(world.desk.overview().unwrap().project.is_some());
    assert!(world.names().is_empty(), "looking installs nothing");
    let plan = world.desk.plan(Request::Install {
        source: offer.source,
        skills: vec![offer.path],
        agents: Vec::new(),
    });
    world.desk.apply(plan.unwrap().id, false).unwrap();
    world.desk.dismiss(&other).unwrap();
    assert!(world.desk.overview().unwrap().suggestions.is_empty());
    assert!(world.desk.review(&id).is_err());
}

#[test]
fn only_folders_that_were_chosen_can_be_sources() {
    let world = World::new();
    let parent = world.dir.path().join("mine");
    let id = |name: &str| {
        let path = std::fs::canonicalize(parent.join(name)).unwrap();
        format!("path:{}", crate::desk::display(&path).replace('\\', "/"))
    };
    let install = |source: String, skill: &str| {
        world.desk.plan(Request::Install {
            source,
            skills: vec![skill.into()],
            agents: vec!["claude-code".into()],
        })
    };
    let (folder, offers) = world
        .desk
        .create(&parent, "notes", "Writes notes.")
        .unwrap();
    assert!(folder.join("SKILL.md").is_file());
    prowess_engine::create_skill(&parent, "secret", "x").unwrap();
    assert!(install(id("secret"), "secret").is_err(), "was never chosen");
    assert!(world.desk.inspect(&id("secret"), "secret").is_err());

    let offer = &offers[0];
    assert_eq!(offer.source, id("notes"));
    let plan = install(offer.source.clone(), &offer.name).unwrap();
    world.desk.apply(plan.id, false).unwrap();
    let skills = world.desk.overview().unwrap().skills;
    assert_eq!(skills[0].name, "notes");
    assert!(world.desk.create(&parent, "notes", "again").is_err());
    assert!(crate::own::check_name("../x").is_err());
}

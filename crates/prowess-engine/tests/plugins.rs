// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Plugins from the offer to the removal, with the agents' own programs where
//! these are on the search path. Everything happens in a folder of its own.

#![allow(clippy::unwrap_used, reason = "a panic is how a test fails")]

use prowess_agents::{Environment, find_program};
use prowess_engine::{Engine, EngineError, PluginChange, PluginOffer};
use prowess_plugins::{Place, Reach};
use std::fs;
use std::path::PathBuf;

struct World {
    dir: tempfile::TempDir,
    engine: Engine,
}

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let root = PathBuf::from(root.to_string_lossy().trim_start_matches(r"\\?\"));
        let home = root.join("home");
        fs::create_dir(&home).unwrap();
        let path = std::env::var_os("PATH").unwrap_or_default();
        let folder = |name: &str| {
            let folder = home.join(name);
            fs::create_dir_all(&folder).unwrap();
            folder
        };
        let env = Environment {
            apps: Vec::new(),
            claude_config_dir: Some(folder(".claude")),
            moved: [
                ("CODEX_HOME", folder(".codex")),
                ("COPILOT_HOME", folder(".copilot")),
                ("GEMINI_CLI_HOME", home.clone()),
            ]
            .into(),
            path: std::env::split_paths(&path).collect(),
            home,
        };
        let engine = Engine::new(root.join("state"), env);
        let world = Self { dir, engine };
        world.write("market/.claude-plugin/marketplace.json", r#"{"name":"trial","owner":{"name":"T"},"plugins":[{"name":"hello","source":"./hello","description":"Says hello"}]}"#);
        world.write("market/.agents/plugins/marketplace.json", r#"{"name":"trial","plugins":[{"name":"hello","source":{"source":"local","path":"./hello"},"policy":{"installation":"AVAILABLE","authentication":"ON_INSTALL"},"category":"Other"}]}"#);
        for manifest in [".claude-plugin", ".codex-plugin"] {
            world.write(
                &format!("market/hello/{manifest}/plugin.json"),
                r#"{"name":"hello","version":"1.0.0","description":"Says hello"}"#,
            );
        }
        world.write(
            "market/hello/skills/greet/SKILL.md",
            "---\nname: greet\ndescription: Says hello.\n---\nSay hello.\n",
        );
        world.write(
            "market/hello/hooks/hooks.json",
            r#"{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"echo hi"}]}]}}"#,
        );
        world
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn market(&self) -> PathBuf {
        self.dir.path().join("market")
    }

    /// Adds the marketplace, as the user would.
    fn add_market(&self, agent: &str) {
        let env = self.engine.environment();
        let mut command = std::process::Command::new(find_program(env, agent).unwrap());
        command.args(["plugin", "marketplace", "add"]);
        command.arg(self.market()).envs(&env.moved);
        command.env("CLAUDE_CONFIG_DIR", env.claude_config_dir.as_ref().unwrap());
        assert!(command.output().unwrap().status.success());
    }

    fn offer(&self, agent: &'static str) -> PluginOffer {
        let offers = self.engine.plugin_offers(&[]);
        assert!(offers.offers.is_empty(), "no agent was asked for");
        PluginOffer {
            agent,
            market: "trial".into(),
            offer: prowess_plugins::Offer {
                name: "hello".into(),
                title: None,
                description: String::new(),
                version: None,
                category: None,
                author: None,
                stars: None,
                installs: None,
                week: None,
                place: Place::Folder {
                    path: self.market().join("hello"),
                },
            },
        }
    }
}

/// Where all agents have to be there, a missing one is an error.
fn has(world: &World, program: &str) -> bool {
    let found = find_program(world.engine.environment(), program).is_some();
    if !found {
        assert!(
            std::env::var_os("PROWESS_NEEDS_AGENTS").is_none(),
            "{program} is missing"
        );
        eprintln!("{program} is not here, so this was not tried");
    }
    found
}

/// Install, look, off, on, remove: each with the agent's own command.
fn cycle(agent: &'static str, program: &str) {
    let world = World::new();
    if !has(&world, program) {
        return;
    }
    world.add_market(program);
    let user = world.engine.user();
    let offer = world.offer(agent);
    let plan = world
        .engine
        .plan_plugin_install(&user, &offer, Reach::User)
        .unwrap();
    assert_eq!(plan.parts.skills, ["greet"]);
    assert!(plan.signs.iter().any(|sign| sign.rule == "plugin-hook"));
    let done = world.engine.apply_plugin(&user, &plan, false).unwrap();
    assert_eq!(done.different, Vec::<String>::new());
    let state = || {
        let found = world.engine.plugins(&user);
        assert_eq!(found.unreadable, []);
        found
            .plugins
            .into_iter()
            .map(|p| (p.id, p.enabled))
            .collect::<Vec<_>>()
    };
    assert_eq!(state(), [("hello@trial".to_string(), true)]);
    let change = |change| {
        let plan = world
            .engine
            .plan_plugin_change(&user, agent, "hello@trial", change);
        world
            .engine
            .apply_plugin(&user, &plan.unwrap(), false)
            .unwrap();
    };
    change(PluginChange::Disable);
    // Copilot leaves one from a folder where it is and only turns it off.
    if agent != "github-copilot" {
        assert_eq!(state(), [("hello@trial".to_string(), false)]);
        change(PluginChange::Enable);
        assert_eq!(state(), [("hello@trial".to_string(), true)]);
        change(PluginChange::Remove);
    }
    assert_eq!(state(), []);
}

#[test]
fn claude_code_does_what_was_agreed() {
    cycle("claude-code", "claude");
}

#[test]
fn codex_does_what_was_agreed() {
    cycle("codex", "codex");
}

#[test]
fn copilot_does_what_was_agreed() {
    cycle("github-copilot", "copilot");
}

#[test]
fn gemini_turns_an_extension_off_and_on_and_removes_it() {
    let world = World::new();
    if !has(&world, "gemini") {
        return;
    }
    world.write(
        "ext/gemini-extension.json",
        r#"{"name":"ext","version":"1.0.0"}"#,
    );
    let source = world.dir.path().join("ext").to_string_lossy().to_string();
    let trusted = serde_json::json!({ &source: "TRUST_FOLDER" }).to_string();
    world.write("home/.gemini/trustedFolders.json", &trusted);
    // It takes only what its own command has installed.
    let env = world.engine.environment();
    let mut command = std::process::Command::new(find_program(env, "gemini").unwrap());
    command.args([
        "extensions",
        "install",
        &source,
        "--consent",
        "--skip-settings",
    ]);
    command.envs(&env.moved);
    let said = command.output().unwrap();
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let user = world.engine.user();
    for (change, left) in [
        (PluginChange::Disable, Some(false)),
        (PluginChange::Enable, Some(true)),
        (PluginChange::Remove, None),
    ] {
        let plan = world
            .engine
            .plan_plugin_change(&user, "gemini-cli", "ext", change);
        world
            .engine
            .apply_plugin(&user, &plan.unwrap(), false)
            .unwrap();
        let now = world.engine.plugins(&user).plugins;
        assert_eq!(now.first().map(|p| p.enabled), left, "{change:?}");
    }
}

#[test]
fn codex_settings_keep_everything_else() {
    let world = World::new();
    world.write(
        "home/.codex/plugins/cache/m/a/1.0.0/plugin.json",
        r#"{"name":"a"}"#,
    );
    let text = "# mine\nmodel = \"x\" # why\n\n[plugins.\"a@m\"]\nenabled = true # keep\n";
    world.write("home/.codex/config.toml", text);
    let user = world.engine.user();
    let plan = world
        .engine
        .plan_plugin_change(&user, "codex", "a@m", PluginChange::Disable)
        .unwrap();
    assert_eq!(
        plan.commands(),
        ["set `enabled = false` for a@m in config.toml"]
    );
    world.engine.apply_plugin(&user, &plan, false).unwrap();
    let now = fs::read_to_string(world.dir.path().join("home/.codex/config.toml")).unwrap();
    assert_eq!(now, text.replace("true", "false"));
}

#[test]
fn a_policy_counts_for_plugins_too() {
    let world = World::new();
    if !has(&world, "claude") {
        return;
    }
    let policy = world.dir.path().join("policy.toml");
    world.write(
        "policy.toml",
        "allow = [\"github:good/*\"]\nfail-on = \"medium\"\n",
    );
    let engine = world.engine.clone().with_policy(policy);
    let user = engine.user();
    let plan = engine
        .plan_plugin_install(&user, &world.offer("claude-code"), Reach::User)
        .unwrap();
    let rules: Vec<_> = plan.refused().iter().map(|one| one.rule.clone()).collect();
    assert_eq!(rules, ["source", "plugin-hook"]);
    assert!(matches!(
        engine.apply_plugin(&user, &plan, true),
        Err(EngineError::NotAllowed(_))
    ));
}

#[test]
fn a_plugin_that_cannot_be_looked_at_is_not_installed() {
    let world = World::new();
    let mut offer = world.offer("claude-code");
    offer.offer.place = Place::Closed {
        why: "A command decides".into(),
    };
    let user = world.engine.user();
    assert!(
        world
            .engine
            .plan_plugin_install(&user, &offer, Reach::User)
            .is_err()
    );
}

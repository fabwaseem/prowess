// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What agents write down, as copied from real ones.

#![allow(clippy::unwrap_used, reason = "a panic is how a test fails")]

use prowess_agents::Environment;
use prowess_plugins::{Found, Keeper, Plugin, Reach, find, markets};
use std::fs;
use std::path::{Path, PathBuf};

struct World {
    dir: tempfile::TempDir,
    env: Environment,
}

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        fs::create_dir(&home).unwrap();
        let env = Environment {
            home,
            ..Environment::default()
        };
        Self { dir, env }
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn json(path: &Path) -> String {
        serde_json::to_string(&path.to_string_lossy()).unwrap()
    }

    fn look(&self, project: Option<&Path>) -> Vec<Plugin> {
        let Found {
            plugins,
            unreadable,
        } = find(&self.env, project);
        assert_eq!(unreadable, []);
        plugins
    }
}

#[test]
fn claude_plugins_are_read_with_their_switches() {
    let world = World::new();
    let plugins = "home/.claude/plugins";
    let mut entries = Vec::new();
    for name in ["on", "off", "never"] {
        let file = world.write(
            &format!("{plugins}/cache/m/{name}/1.0.0/.claude-plugin/plugin.json"),
            &format!(r#"{{"name":"{name}","description":"D"}}"#),
        );
        let folder = World::json(file.parent().unwrap().parent().unwrap());
        entries.push(format!(
            r#""{name}@m":[{{"scope":"user","installPath":{folder},"version":"1.0.0"}}]"#
        ));
    }
    let project = world.dir.path().join("work");
    fs::create_dir(&project).unwrap();
    entries.push(format!(
        r#""here@m":[{{"scope":"local","installPath":"/gone","projectPath":{}}}]"#,
        World::json(&project)
    ));
    let list = format!(r#"{{"version":2,"plugins":{{{}}}}}"#, entries.join(","));
    let path = world.write(&format!("{plugins}/installed_plugins.json"), &list);
    world.write(
        "home/.claude/settings.json",
        r#"{"enabledPlugins":{"on@m":true,"off@m":false}}"#,
    );
    world.write(
        "work/.claude/settings.local.json",
        r#"{"enabledPlugins":{"on@m":false,"here@m":true}}"#,
    );
    let account = format!("{plugins}/synced/someone");
    world.write(
        &format!("{account}/1234/.claude-plugin/plugin.json"),
        r#"{"name":"design"}"#,
    );
    world.write(&format!("{account}/1234.meta.json"), "{}");
    world.write(&format!("{account}/half/plugin.json"), r#"{"name":"half"}"#);

    let shown = |plugins: Vec<Plugin>| -> Vec<(String, bool, Reach, Keeper)> {
        let show = |p: Plugin| (p.id, p.enabled, p.reach, p.keeper);
        plugins.into_iter().map(show).collect()
    };
    let user = |id: &str, on| (id.to_string(), on, Reach::User, Keeper::User);
    let synced = (
        "design@synced".to_string(),
        true,
        Reach::User,
        Keeper::Account,
    );
    assert_eq!(
        shown(world.look(None)),
        [
            synced.clone(),
            user("never@m", false),
            user("off@m", false),
            user("on@m", true)
        ]
    );
    assert_eq!(
        shown(world.look(Some(&project))),
        [
            synced,
            ("here@m".to_string(), true, Reach::Local, Keeper::User),
            user("never@m", false),
            user("off@m", false),
            user("on@m", false)
        ]
    );

    fs::write(&path, list.replace("\"version\":2", "\"version\":3")).unwrap();
    let found = find(&world.env, None);
    assert_eq!(found.unreadable.len(), 1, "a newer list is not guessed at");
}

#[test]
fn codex_plugins_are_read_from_its_settings_and_cache() {
    let world = World::new();
    let cache = "home/.codex/plugins/cache";
    for place in ["m/a/1.0.0", "m/b/1.0.0", "openai-bundled/browser/26.1"] {
        world.write(&format!("{cache}/{place}/.codex-plugin/plugin.json"), "{}");
    }
    world.write(
        &format!("{cache}/remote/mail/2.0.0/.app.json"),
        r#"{"apps":{"mail":{}}}"#,
    );
    world.write(
        &format!("{cache}/remote/mail/.codex-remote-plugin-install.json"),
        "{}",
    );
    world.write(
        "home/.codex/config.toml",
        "[plugins.\"a@m\"]\n[plugins.\"b@m\"]\nenabled = false\n[plugins.\"gone@m\"]\nenabled = true\n[plugins.\"browser@openai-bundled\"]\nenabled = true\n",
    );
    let found: Vec<_> = world
        .look(None)
        .into_iter()
        .map(|p| (p.id, p.enabled, p.keeper))
        .collect();
    assert_eq!(
        found,
        [
            ("a@m".to_string(), true, Keeper::User),
            ("b@m".to_string(), false, Keeper::User),
            ("browser@openai-bundled".to_string(), true, Keeper::Agent),
            ("mail@remote".to_string(), true, Keeper::Account),
        ]
    );
    world.write("home/.codex/config.toml", "key = \"secret\" secret");
    let problem = &find(&world.env, None).unreadable[0].1;
    assert!(!problem.contains("secret"), "{problem}");
}

#[test]
fn copilot_gemini_and_opencode_are_read_too() {
    let world = World::new();
    world.write(
        "home/.copilot/installed-plugins/m/tool/plugin.json",
        r#"{"name":"tool","version":"1.1.0"}"#,
    );
    let market = world.write("market/.claude-plugin/marketplace.json", r#"{"name":"live","plugins":[{"name":"linked","source":"./linked"},{"name":"removed","source":"./linked"}]}"#);
    world.write("market/linked/plugin.json", r#"{"name":"linked"}"#);
    let market = World::json(market.parent().unwrap().parent().unwrap());
    world.write(
        "home/.copilot/settings.json",
        &format!(r#"{{"enabledPlugins":{{"tool@m":false,"linked@live":true,"removed@live":false}},"extraKnownMarketplaces":{{"live":{{"source":{{"source":"directory","path":{market}}}}}}}}}"#),
    );
    let root = "home/.gemini/extensions";
    world.write(
        &format!("{root}/folder/gemini-extension.json"),
        r#"{"name":"ext","version":"2.0.0"}"#,
    );
    world.write(&format!("{root}/not-one/readme.md"), "x");
    let home = world.env.home.to_string_lossy().replace('\\', "/");
    world.write(
        &format!("{root}/extension-enablement.json"),
        &format!(
            r#"{{"ext":{{"overrides":["!/{}/*"]}}}}"#,
            home.trim_start_matches('/')
        ),
    );
    world.write(
        "home/.config/opencode/opencode.json",
        r#"{ /* mine */ "plugin": ["@owner/helper@1.2.0", ["with-options", {}], "-off"] }"#,
    );
    world.write("home/.config/opencode/plugins/own.ts", "x");
    let found: Vec<_> = world
        .look(None)
        .into_iter()
        .map(|p| (p.agent, p.id, p.version, p.enabled))
        .collect();
    let one = |agent, id: &str, version: Option<&str>, on| {
        (agent, id.to_string(), version.map(String::from), on)
    };
    assert_eq!(
        found,
        [
            one("opencode", "@owner/helper@1.2.0", Some("1.2.0"), true),
            one("gemini-cli", "ext", Some("2.0.0"), false),
            one("github-copilot", "linked@live", None, true),
            one("opencode", "own.ts", None, true),
            one("github-copilot", "tool@m", Some("1.1.0"), false),
            one("opencode", "with-options", None, true),
        ]
    );
}

#[test]
fn marketplaces_that_the_user_added_are_known() {
    let world = World::new();
    let list = world.write(
        "market/.claude-plugin/marketplace.json",
        r#"{"name":"m","plugins":[{"name":"a","source":"./a"}]}"#,
    );
    let folder = World::json(list.parent().unwrap().parent().unwrap());
    world.write(
        "home/.claude/plugins/known_marketplaces.json",
        &format!(r#"{{"m":{{"source":{{}},"installLocation":{folder}}}}}"#),
    );
    let known = markets(&world.env);
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].read().unwrap().offers[0].name, "a");
}

#[test]
fn droid_qwen_grok_and_qoder_are_read_too() {
    let world = World::new();
    let work = world.dir.path().join("work");
    fs::create_dir(&work).unwrap();
    let folder = |at: &str, name: &str, manifest: &str| {
        let text = format!(r#"{{"name":"{name}","version":"1.0.0"}}"#);
        let file = world.write(&format!("home/{at}/{manifest}"), &text);
        let up = manifest.split('/').count();
        World::json(file.ancestors().nth(up).unwrap())
    };

    let manifest = ".claude-plugin/plugin.json";
    let path = folder(".factory/plugins/cache/m/d/1", "d", manifest);
    for (id, scope) in [
        ("d@m", "user"),
        ("ours@m", "project"),
        ("theirs@m", "project"),
    ] {
        world.write(
            &format!("home/.factory/plugins/installed_plugins/{id}-{scope}.json"),
            &format!(r#"{{"schemaVersion":1,"pluginId":"{id}","entry":{{"scope":"{scope}","installPath":{path},"version":"1e3f5d3c6b3b"}}}}"#),
        );
    }
    world.write(
        "home/.factory/settings.json",
        r#"{"enabledPlugins":{"d@m":true}}"#,
    );
    world.write(
        "work/.factory/settings.json",
        r#"{"enabledPlugins":{"ours@m":true}}"#,
    );

    folder(".qwen/extensions/q", "q", "qwen-extension.json");
    let rule = format!(
        "!/{}/*",
        work.to_string_lossy()
            .replace('\\', "/")
            .trim_start_matches('/')
    );
    world.write(
        "home/.qwen/extensions/extension-enablement.json",
        &format!(r#"{{"q":{{"overrides":["{rule}"]}}}}"#),
    );

    folder(".grok/installed-plugins/g-1/plugins/g", "g", manifest);
    let path = World::json(&world.env.home.join(".grok/installed-plugins/g-1"));
    world.write(
        "home/.grok/installed-plugins/registry.json",
        &format!(r#"{{"version":1,"repos":{{"g-1":{{"kind":{{"type":"Git","subdir":"plugins/g"}},"path":{path},"plugins":{{"g":{{"subdir":"plugins/g","version":"1.0.1"}}}}}}}}}}"#),
    );
    world.write(
        "home/.grok/config.toml",
        "[plugins]\nenabled = []\ndisabled = [\"g\"]\n",
    );

    let path = folder(".qoder/plugins/cache/m/o/1", "o", manifest);
    world.write(
        "home/.qoder/plugins/installed_plugins_v2.json",
        &format!(r#"{{"version":2,"plugins":{{"o@m":[{{"scope":"project","installPath":{path},"version":"1.0.0","projectPath":{}}}]}}}}"#, World::json(&work)),
    );
    world.write(
        "work/.qoder/settings.json",
        r#"{"enabledPlugins":{"o@m":true}}"#,
    );

    let found = world.look(Some(&work));
    let files = found.iter().map(|p| p.path.as_deref().unwrap());
    assert!(files.into_iter().all(Path::is_dir), "{found:?}");
    let found: Vec<_> = found
        .into_iter()
        .map(|p| (p.agent, p.id, p.version.unwrap(), p.reach, p.enabled))
        .collect();
    let one = |agent, id: &str, version: &str, reach, on| {
        (agent, id.to_string(), version.to_string(), reach, on)
    };
    assert_eq!(
        found,
        [
            one("droid", "d@m", "1.0.0", Reach::User, true),
            one("grok", "g", "1.0.1", Reach::User, false),
            one("qoder", "o@m", "1.0.0", Reach::Project, true),
            one("droid", "ours@m", "1.0.0", Reach::Project, true),
            one("qwen-code", "q", "1.0.0", Reach::User, false),
        ]
    );
    assert_eq!(world.look(None).len(), 3);
}

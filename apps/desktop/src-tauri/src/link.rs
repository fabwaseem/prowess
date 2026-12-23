// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! `prowess://` links. A website can say with one what somebody might want.
//! It is only a name: the window asks before it looks at it, and installing
//! goes the usual way, with a plan and a yes.

use crate::desk::Desk;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tauri_plugin_deep_link::DeepLinkExt;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Linked {
    Skill { source: String, name: String },
    Server { name: String },
    Plugin { name: String },
}

/// Nothing but plain names. Everything else is refused, not repaired.
pub fn parse(link: &str) -> Option<Linked> {
    let rest = link.strip_prefix("prowess://")?;
    let (kind, rest) = rest.split_once('/')?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let plain = |part: &str| {
        let fine = |c: char| c.is_ascii_alphanumeric() || "-_.@".contains(c);
        (1..=100).contains(&part.len())
            && part.chars().all(fine)
            && part.starts_with(|c: char| c.is_ascii_alphanumeric())
    };
    let parts: Vec<&str> = rest.split('/').collect();
    if !parts.iter().all(|part| plain(part)) {
        return None;
    }
    match (kind, parts[..].as_ref()) {
        ("skill", [owner, repository, name]) if !rest.contains('@') => Some(Linked::Skill {
            source: format!("github:{owner}/{repository}"),
            name: (*name).into(),
        }),
        ("server", [_, _]) if !rest.contains('@') => Some(Linked::Server { name: rest.into() }),
        ("plugin", [name]) => Some(Linked::Plugin {
            name: (*name).into(),
        }),
        _ => None,
    }
}

/// Keeps the first link that makes sense until the window asks for it.
fn opened<R: Runtime>(app: &AppHandle<R>, links: impl Iterator<Item = String>) {
    if let Some(linked) = links.filter_map(|link| parse(&link)).next() {
        app.state::<Desk>().keep_link(linked);
        // The window may not be there yet. Then it asks when it is.
        let _ = app.emit("link", ());
    }
    show(app);
}

/// Brings the window to the front, also when Prowess is started once more.
pub fn show<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn set_up<R: Runtime>(app: &AppHandle<R>) {
    let strings = |urls: Vec<tauri::Url>| urls.into_iter().map(String::from);
    // A copy without an installer has no links, and works all the same.
    if let Ok(Some(urls)) = app.deep_link().get_current() {
        opened(app, strings(urls));
    }
    let handle = app.clone();
    app.deep_link()
        .on_open_url(move |event| opened(&handle, strings(event.urls())));
}

#[tauri::command]
pub fn take_link(desk: State<'_, Desk>) -> Option<Linked> {
    desk.take_link()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_a_kind_and_a_plain_name() {
        let skill = Linked::Skill {
            source: "github:anthropics/skills".into(),
            name: "pdf".into(),
        };
        assert_eq!(
            parse("prowess://skill/anthropics/skills/pdf"),
            Some(skill.clone())
        );
        assert_eq!(parse("prowess://skill/anthropics/skills/pdf/"), Some(skill));
        let server = parse("prowess://server/io.github.github/github-mcp-server");
        assert!(matches!(server, Some(Linked::Server { name }) if name.contains('/')));
        assert!(parse("prowess://plugin/review@some-list").is_some());
        for bad in [
            "https://skill/a/b/c",
            "prowess://skill/a/b",
            "prowess://skill/a/b/../c",
            "prowess://skill/a/b/c?yes=1",
            "prowess://skill/a/b/c%20d",
            "prowess://skill/-a/b/c",
            "prowess://skill/a/b/c/d",
            "prowess://server/npx",
            "prowess://server/a/b c",
            "prowess://install/a/b/c",
            "prowess://plugin/--yes",
            "prowess:skill/a/b/c",
            "prowess://",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}

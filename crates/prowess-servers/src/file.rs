// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Changing one server in an agent's file, and nothing else.
//!
//! These files belong to the user and the agent. They hold comments, passwords
//! and settings that Prowess knows nothing about, so a change is made in the
//! text itself. Afterwards the old and the new text are read and compared; if
//! anything but that one server differs, the change is thrown away.

use crate::store::{Store, Switch};
use crate::style::{Format, Words};
use crate::{Entry, Link, ServerError, yaml};
use jsonc_parser::ParseOptions;
use jsonc_parser::cst::{CstInputValue, CstObject, CstRootNode};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};
use std::fmt;
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, TableLike};

/// An entry exactly as it was, to be put back. It may hold passwords, so it
/// does not print.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Raw(Json);

impl Raw {
    /// Whether any of these is one of its values, or a part of one.
    pub fn has_text(&self, wanted: &[&str]) -> bool {
        fn any(value: &Json, wanted: &[&str]) -> bool {
            match value {
                Json::String(text) => wanted.iter().any(|one| text.contains(one)),
                Json::Array(all) => all.iter().any(|value| any(value, wanted)),
                Json::Object(all) => all.values().any(|value| any(value, wanted)),
                _ => false,
            }
        }
        any(&self.0, wanted)
    }
}

impl fmt::Debug for Raw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Raw(..)")
    }
}

/// The text of an agent's file, and where in it the servers are.
#[derive(Clone)]
pub struct File {
    store: &'static Store,
    text: String,
    /// The keys that lead to the servers.
    path: Vec<String>,
    all: Json,
}

impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "File({} {})", self.store.agent, self.path.join("."))
    }
}

impl File {
    /// Reads the text of a file. An empty text is a file without servers.
    pub fn read(store: &'static Store, text: &str) -> Result<Self, ServerError> {
        let all = parse(store.words, text)?;
        let mut path = own_path(store.words);
        // OpenCode's newer format has one more level.
        let newer = all.pointer("/mcp/servers").and_then(Json::as_object);
        if store.words == Words::OpenCode
            && newer.is_some_and(|servers| !servers.contains_key("type"))
        {
            path.push("servers".into());
        }
        Self::with_path(store, text, path, all)
    }

    /// The servers that Claude Code keeps in the user's file for one project.
    /// `None` if there are none.
    pub fn private(
        store: &'static Store,
        text: &str,
        project: &str,
    ) -> Result<Option<Self>, ServerError> {
        if store.words != Words::Claude {
            return Ok(None);
        }
        let all = parse(store.words, text)?;
        let projects = all.get("projects").and_then(Json::as_object);
        let same = |key: &&String| same_folder(key, project);
        let Some(key) = projects.and_then(|projects| projects.keys().find(same)) else {
            return Ok(None);
        };
        let mut path = vec!["projects".into(), key.clone()];
        path.extend(own_path(store.words));
        if step(&all, &path).is_none() {
            return Ok(None);
        }
        Self::with_path(store, text, path, all).map(Some)
    }

    fn with_path(
        store: &'static Store,
        text: &str,
        path: Vec<String>,
        all: Json,
    ) -> Result<Self, ServerError> {
        let found = step(&all, &path);
        if found.is_some_and(|found| !(found.is_object() || found.is_null())) {
            return Err(ServerError::Unexpected(path.join(".")));
        }
        Ok(Self {
            store,
            text: text.into(),
            path,
            all,
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    fn servers(&self) -> Option<&Map<String, Json>> {
        step(&self.all, &self.path)?.as_object()
    }

    pub fn entries(&self) -> Vec<Entry> {
        let read =
            |(name, entry): (&String, &Json)| self.store.words.read(name, entry, self.store.switch);
        // What Goose brings along itself stands in the same list.
        let is_server = |(_, entry): &(&String, &Json)| {
            let kind = entry.get("type").and_then(Json::as_str);
            self.store.words != Words::Goose
                || matches!(kind, Some("stdio" | "streamable_http" | "sse"))
        };
        let servers = self.servers().into_iter().flatten();
        servers.filter(is_server).map(read).collect()
    }

    pub fn raw(&self, name: &str) -> Option<Raw> {
        self.servers()?.get(name).cloned().map(Raw)
    }

    /// Adds a server, or replaces the one with that name.
    pub fn put(&self, name: &str, link: &Link) -> Result<Self, ServerError> {
        let mut entry = self.store.words.write(link).map_err(ServerError::Cannot)?;
        if self.store.words.style().named {
            entry["name"] = name.into();
        }
        if self.is_newer_opencode() {
            // It reads this shape as well.
            entry["disabled"] = false.into();
        }
        self.set(name, Some(entry))
    }

    /// Changes how it is reached, and leaves every other setting alone.
    pub fn relink(&self, name: &str, link: &Link) -> Result<Self, ServerError> {
        let gone = || ServerError::NoSuchServer(name.into());
        let mut entry = self.raw(name).ok_or_else(gone)?.0;
        let entries = self.entries().into_iter();
        let old = entries
            .filter(|entry| entry.name == name)
            .find_map(|entry| entry.link.ok());
        let write = |link: &Link| self.store.words.write(link).map_err(ServerError::Cannot);
        let (old, new) = (write(&old.ok_or_else(gone)?)?, write(link)?);
        let (Json::Object(entry_map), Json::Object(old), Json::Object(new)) =
            (&mut entry, old, new)
        else {
            return Err(gone());
        };
        entry_map.retain(|key, _| !old.contains_key(key) || new.contains_key(key));
        for (key, value) in new {
            // Such as whether it is on.
            if old.get(&key) != Some(&value) {
                entry_map.insert(key, value);
            }
        }
        self.set(name, Some(entry))
    }

    pub fn put_back(&self, name: &str, raw: &Raw) -> Result<Self, ServerError> {
        self.set(name, Some(raw.0.clone()))
    }

    pub fn remove(&self, name: &str) -> Result<Self, ServerError> {
        self.set(name, None)
    }

    pub fn switch(&self, name: &str, on: bool) -> Result<Self, ServerError> {
        let servers = self.servers();
        let mut entry = servers
            .and_then(|servers| servers.get(name))
            .filter(|entry| entry.is_object())
            .cloned()
            .ok_or_else(|| ServerError::NoSuchServer(name.into()))?;
        let Switch::Key(key, off) = self.store.switch else {
            let reason = "it has no setting to turn a server off".into();
            return Err(ServerError::Cannot(reason));
        };
        let (key, off) = if self.is_newer_opencode() {
            ("disabled", true)
        } else {
            (key, off)
        };
        entry[key] = (if on { !off } else { off }).into();
        self.set(name, Some(entry))
    }

    fn is_newer_opencode(&self) -> bool {
        self.store.words == Words::OpenCode && self.path.len() == 2
    }

    fn set(&self, name: &str, entry: Option<Json>) -> Result<Self, ServerError> {
        if entry.is_none() && self.raw(name).is_none() {
            return Err(ServerError::NoSuchServer(name.into()));
        }
        let text = match self.store.words.style().format {
            Format::Json => self.set_json(name, entry.as_ref())?,
            Format::Toml | Format::TomlList => self.set_toml(name, entry.as_ref())?,
            Format::Yaml => self.set_yaml(name, entry.as_ref())?,
        };
        let all = parse(self.store.words, &text)?;
        if tidy(&all, &self.path) != tidy(&self.expected(name, entry), &self.path) {
            return Err(ServerError::NotAlone);
        }
        Self::with_path(self.store, &text, self.path.clone(), all)
    }

    /// What the file should say afterwards.
    fn expected(&self, name: &str, entry: Option<Json>) -> Json {
        let mut all = self.all.clone();
        let mut place = &mut all;
        for key in &self.path {
            let map = place.as_object_mut().expect("checked when it was read");
            place = map.entry(key.clone()).or_insert(Json::Null);
            if place.is_null() {
                *place = Json::Object(Map::new());
            }
        }
        let servers = place.as_object_mut().expect("checked when it was read");
        match entry {
            Some(entry) => servers.insert(name.into(), entry),
            None => servers.remove(name),
        };
        all
    }

    fn set_json(&self, name: &str, entry: Option<&Json>) -> Result<String, ServerError> {
        // Some editors on Windows put a mark at the start.
        let (mark, text) = match self.text.strip_prefix('\u{feff}') {
            Some(rest) => ("\u{feff}", rest),
            None => ("", self.text.as_str()),
        };
        let root = CstRootNode::parse(text, &options()).map_err(|_| self.unreadable())?;
        let unexpected = || ServerError::Unexpected(self.path.join("."));
        let mut place = root.object_value_or_create().ok_or_else(unexpected)?;
        for key in &self.path {
            place = place.object_value_or_create(key).ok_or_else(unexpected)?;
        }
        let known = place.get(name);
        match (known, entry) {
            (Some(known), Some(entry)) => match (known.object_value(), entry.as_object()) {
                // Key by key, so that comments inside stay.
                (Some(inside), Some(entry)) => update(&inside, entry),
                _ => known.set_value(input(entry)),
            },
            (Some(known), None) => known.remove(),
            (None, Some(entry)) => {
                place.ensure_multiline();
                place.append(name, input(entry));
            }
            (None, None) => {}
        }
        let mut text = format!("{mark}{root}");
        if self.text.trim().is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        Ok(text)
    }

    fn set_toml(&self, name: &str, entry: Option<&Json>) -> Result<String, ServerError> {
        let mut document: DocumentMut = self.text.parse().map_err(|_| self.unreadable())?;
        let unexpected = || ServerError::Unexpected(self.path.join("."));
        let new = entry.map(|entry| toml_entry(entry).ok_or_else(unexpected));
        let new = new.transpose()?;
        let (key, before) = (&self.path[0], self.raw(name));
        if self.store.words.style().format == Format::TomlList {
            let list = document
                .entry(key)
                .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()));
            let list = list.as_array_of_tables_mut().ok_or_else(unexpected)?;
            let is_it = |table: &Table| table.get("name").and_then(Item::as_str) == Some(name);
            let at = list.iter().position(is_it);
            match (at, new) {
                (Some(at), None) => drop(list.remove(at)),
                (None, Some(new)) => list.push(new),
                (Some(at), Some(new)) => {
                    let known = list.get_mut(at).ok_or_else(unexpected)?;
                    replace(known, &new, before.as_ref(), entry);
                }
                (None, None) => {}
            }
            return Ok(document.to_string());
        }
        let section = document.entry(key).or_insert_with(|| {
            let mut table = Table::new();
            table.set_implicit(true);
            Item::Table(table)
        });
        let servers = section.as_table_like_mut().ok_or_else(unexpected)?;
        match new {
            None => {
                servers.remove(name);
            }
            Some(new) => match servers.get_mut(name).and_then(Item::as_table_like_mut) {
                Some(known) => replace(known, &new, before.as_ref(), entry),
                None => {
                    servers.insert(name, Item::Table(new));
                }
            },
        }
        Ok(document.to_string())
    }

    fn set_yaml(&self, name: &str, entry: Option<&Json>) -> Result<String, ServerError> {
        let unusual = || {
            let why = "it is written in a way that Prowess cannot change without touching more";
            ServerError::Cannot(why.into())
        };
        let mut path: Vec<&str> = self.path.iter().map(String::as_str).collect();
        path.push(name);
        let known = self.raw(name);
        let known = known.as_ref().and_then(|raw| raw.0.as_object());
        let (Some(known), Some(new)) = (known, entry.and_then(Json::as_object)) else {
            return yaml::set(&self.text, &path, entry).ok_or_else(unusual);
        };
        // Key by key, so that comments inside stay.
        let mut text = self.text.clone();
        let new_ones = ordered(new)
            .into_iter()
            .filter(|key| !known.contains_key(*key));
        for key in known.keys().chain(new_ones) {
            if known.get(key) != new.get(key) {
                path.push(key);
                text = yaml::set(&text, &path, new.get(key)).ok_or_else(unusual)?;
                path.pop();
            }
        }
        Ok(text)
    }

    fn unreadable(&self) -> ServerError {
        unreadable(self.store.words)
    }
}

fn own_path(words: Words) -> Vec<String> {
    let keys = words.style().section.iter();
    keys.map(ToString::to_string).collect()
}

fn toml_entry(entry: &Json) -> Option<Table> {
    let mut new: DocumentMut = toml::to_string(entry).ok()?.parse().ok()?;
    if let Some(entry) = entry.as_object() {
        let order = ordered(entry);
        let place = |key: &toml_edit::Key| order.iter().position(|o| *o == key.get());
        new.sort_values_by(|a, _, b, _| place(a).cmp(&place(b)));
    }
    Some(new.as_table().clone())
}

/// What stays the same keeps its layout.
fn replace(known: &mut dyn TableLike, new: &Table, before: Option<&Raw>, entry: Option<&Json>) {
    let old: Vec<String> = known.iter().map(|(key, _)| key.to_string()).collect();
    for key in old {
        if !new.contains_key(&key) {
            known.remove(&key);
        }
    }
    for (key, item) in new.iter() {
        let was = before.and_then(|raw| raw.0.get(key));
        if was.is_none() || was != entry.and_then(|entry| entry.get(key)) {
            known.insert(key, item.clone());
        }
    }
}

fn update(place: &CstObject, entry: &Map<String, Json>) {
    for known in place.properties() {
        if known
            .decoded_name()
            .is_none_or(|name| !entry.contains_key(&name))
        {
            known.remove();
        }
    }
    for (key, value) in entry {
        match place.get(key) {
            Some(known) if known.to_serde_value().as_ref() == Some(value) => {}
            Some(known) => known.set_value(input(value)),
            None => {
                place.append(key, input(value));
            }
        }
    }
}

fn input(value: &Json) -> CstInputValue {
    match value {
        Json::Null => CstInputValue::Null,
        Json::Bool(value) => CstInputValue::Bool(*value),
        Json::Number(value) => CstInputValue::Number(value.to_string()),
        Json::String(value) => CstInputValue::String(value.clone()),
        Json::Array(items) => CstInputValue::Array(items.iter().map(input).collect()),
        Json::Object(map) => {
            let own = |key: &String| (key.clone(), input(&map[key]));
            CstInputValue::Object(ordered(map).into_iter().map(own).collect())
        }
    }
}

/// As people write an entry: first what it is, then the details.
pub(crate) fn ordered(map: &Map<String, Json>) -> Vec<&String> {
    const FIRST: &[&str] = &[
        "name",
        "type",
        "transport",
        "command",
        "cmd",
        "args",
        "url",
        "uri",
    ];
    let place = |key: &str| FIRST.iter().position(|first| *first == key);
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_by_key(|key| place(key).unwrap_or(FIRST.len()));
    keys
}

fn options() -> ParseOptions {
    // Comments and trailing commas only. The other liberties would let
    // through what the agent then refuses.
    ParseOptions {
        allow_comments: true,
        allow_trailing_commas: true,
        allow_loose_object_property_names: false,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_extended_string_escapes: false,
        allow_non_finite_numbers: false,
    }
}

fn unreadable(words: Words) -> ServerError {
    ServerError::Unreadable(match words.style().format {
        Format::Json => "JSON",
        Format::Toml | Format::TomlList => "TOML",
        Format::Yaml => "YAML",
    })
}

pub(crate) fn parse(words: Words, text: &str) -> Result<Json, ServerError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim().is_empty() {
        return Ok(Json::Object(Map::new()));
    }
    let format = words.style().format;
    let all = match format {
        Format::Toml | Format::TomlList => {
            // Dates become text, which is enough to compare them.
            let table: toml::Table = text.parse().map_err(|_| unreadable(words))?;
            let mut all = serde_json::to_value(table).map_err(|_| unreadable(words))?;
            if format == Format::TomlList
                && let Some(list) = all.get_mut(words.style().section[0])
            {
                *list = by_name(list).ok_or_else(|| unreadable(words))?;
            }
            all
        }
        Format::Json => {
            let root = CstRootNode::parse(text, &options()).map_err(|_| unreadable(words))?;
            root.to_serde_value().ok_or(unreadable(words))?
        }
        Format::Yaml => yaml::parse(text).ok_or(unreadable(words))?,
    };
    if all.is_object() {
        Ok(all)
    } else {
        Err(unreadable(words))
    }
}

/// A list in which each entry says its name. Two of one name are not
/// understood.
fn by_name(list: &Json) -> Option<Json> {
    let mut all = Map::new();
    for entry in list.as_array()? {
        let name = entry.get("name")?.as_str()?;
        if all.insert(name.into(), entry.clone()).is_some() {
            return None;
        }
    }
    Some(all.into())
}

/// Without the folder of servers if it is empty: TOML does not write those.
fn tidy(all: &Json, path: &[String]) -> Json {
    let mut all = all.clone();
    if let [first, rest @ ..] = path
        && let Some(map) = all.as_object_mut()
        && let Some(inside) = map.get(first).map(|inside| tidy(inside, rest))
    {
        if inside.is_null() || inside.as_object().is_some_and(Map::is_empty) {
            map.remove(first);
        } else {
            map.insert(first.clone(), inside);
        }
    }
    all
}

fn step<'a>(all: &'a Json, path: &[String]) -> Option<&'a Json> {
    path.iter().try_fold(all, |place, key| place.get(key))
}

/// Whether two spellings mean one folder: `D:/a` and `d:\a\`.
fn same_folder(a: &str, b: &str) -> bool {
    let plain = |path: &str| {
        let path = path.strip_prefix(r"\\?\").unwrap_or(path);
        let path = path.replace('\\', "/");
        let path = path.trim_end_matches('/');
        if cfg!(windows) {
            path.to_lowercase()
        } else {
            path.into()
        }
    };
    plain(a) == plain(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{STORES, store};
    use std::collections::BTreeMap;

    fn link(args: &[&str]) -> Link {
        Link::Local {
            command: "npx".into(),
            args: args.iter().map(|arg| (*arg).into()).collect(),
            env: BTreeMap::new(),
            cwd: None,
        }
    }

    fn file(agent: &str, text: &str) -> File {
        File::read(store(agent).expect("known"), text).expect("readable")
    }

    const WITH_COMMENTS: &str = "{\r\n  // mine\r\n  \"theme\": 1.50,\r\n  \"mcpServers\": {\r\n    \"old\": { \"command\": \"a\", /* why */ \"args\": [] }, // note\r\n  },\r\n}\r\n";

    #[test]
    fn everything_else_keeps_every_byte() {
        let before = file("cursor", WITH_COMMENTS);
        let after = before.put("new", &link(&["-y"])).expect("added");
        let text = after.text();
        for part in ["// mine", "1.50", "/* why */", "// note"] {
            assert!(text.contains(part), "{part} is gone from {text}");
        }
        assert!(
            !text.replace("\r\n", "").contains('\n'),
            "line ends are mixed: {text:?}"
        );
        assert_eq!(after.entries().len(), 2);
        assert_eq!(after.remove("new").expect("removed").text(), WITH_COMMENTS);
    }

    #[test]
    fn toml_keeps_comments_and_order() {
        let text = "# mine\nmodel = \"x\"  # why\n\n[mcp_servers.old]\ncommand = \"a\"\n# keep\nstartup_timeout_sec = 5\n\n[tui]\ntheme = 'dark'\nsince = 2026-01-02\n";
        let before = file("codex", text);
        let after = before.put("new", &link(&["-y", "b"])).expect("added");
        for part in [
            "# mine",
            "# why",
            "# keep",
            "theme = 'dark'",
            "[mcp_servers.new]",
        ] {
            assert!(
                after.text().contains(part),
                "{part} is gone from {}",
                after.text()
            );
        }
        assert_eq!(after.remove("new").expect("removed").text(), text);
        let off = before.switch("old", false).expect("has a switch");
        assert!(off.text().contains("# keep") && !off.entries()[0].enabled);
        assert!(off.switch("old", true).expect("on again").entries()[0].enabled);
    }

    #[test]
    fn starts_a_file_for_every_agent() {
        for store in STORES {
            let empty = File::read(store, "").expect("readable");
            let full = empty.put("a b", &link(&[])).expect("added");
            let again = File::read(store, full.text()).expect("readable");
            assert_eq!(again.entries()[0].link, Ok(link(&[])), "{}", store.agent);
            assert!(full.text().ends_with('\n'), "{:?}", full.text());
        }
    }

    #[test]
    fn an_entry_can_be_put_back_as_it_was() {
        let text = r#"{"mcpServers":{"a":{"command":"x","odd":[1,{"b":null}]},"c":{"url":"u"}}}"#;
        let before = file("claude-code", text);
        let raw = before.raw("a").expect("there");
        assert!(!format!("{raw:?} {before:?}").contains("odd"));
        let changed = before.put("a", &link(&[])).expect("replaced");
        assert_ne!(changed.raw("a"), Some(raw.clone()));
        let back = changed.put_back("a", &raw).expect("put back");
        assert_eq!(back.raw("a"), Some(raw));
        assert_eq!(back.all, before.all);
    }

    #[test]
    fn broken_and_strange_files_are_left_alone() {
        let claude = store("claude-code").expect("known");
        for text in ["{", "[]", "{\"a\":secret}", "{'a': 1}"] {
            let error = File::read(claude, text).expect_err("not readable");
            assert!(matches!(error, ServerError::Unreadable("JSON")));
            assert!(!error.to_string().contains("secret"));
        }
        let error = File::read(claude, r#"{"mcpServers": 5}"#);
        assert!(matches!(error, Err(ServerError::Unexpected(_))));
        // Two of the same name: which one counts is anyone's guess.
        let twice = r#"{"mcpServers":{"a":{"command":"x"},"a":{"command":"y"}}}"#;
        let removed = file("claude-code", twice).remove("a");
        assert!(matches!(removed, Err(ServerError::NotAlone)), "{removed:?}");
    }

    #[test]
    fn opencode_may_have_the_newer_format() {
        let text = r#"{"mcp":{"servers":{"a":{"type":"local","command":["x"]}}}}"#;
        let new = file("opencode", text).put("b", &link(&[])).expect("added");
        let names: Vec<_> = new.entries().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["a", "b"]);
        assert!(!new.switch("b", false).expect("off").entries()[1].enabled);
    }

    #[test]
    fn finds_what_claude_keeps_for_one_project() {
        let claude = store("claude-code").expect("known");
        let text = r#"{"projects":{"D:/a/b":{"mcpServers":{"mine":{"command":"x"}}},"/c":{}}}"#;
        let found = File::private(claude, text, "D:/a/b/").expect("readable");
        assert_eq!(found.expect("there").entries()[0].name, "mine");
        assert!(
            File::private(claude, text, "/c")
                .expect("readable")
                .is_none()
        );
        assert!(
            File::private(claude, text, "/x")
                .expect("readable")
                .is_none()
        );
    }
}

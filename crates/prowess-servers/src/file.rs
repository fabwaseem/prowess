//! Changing one server in an agent's file, and nothing else.
//!
//! These files belong to the user and the agent. They hold comments, passwords
//! and settings that Prowess knows nothing about, so a change is made in the
//! text itself. Afterwards the old and the new text are read and compared; if
//! anything but that one server differs, the change is thrown away.

use crate::store::{Store, Switch, Words};
use crate::{Entry, Link, ServerError};
use jsonc_parser::ParseOptions;
use jsonc_parser::cst::{CstInputValue, CstObject, CstRootNode};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};
use std::fmt;
use toml_edit::{DocumentMut, Item, Table};

/// An entry exactly as it was, to be put back. It may hold passwords, so it
/// does not print.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Raw(Json);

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
        let mut path = vec![store.words.section().to_string()];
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
        let section = store.words.section();
        let path = vec!["projects".into(), key.clone(), section.into()];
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
        if found.is_some_and(|found| !found.is_object()) {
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
        self.servers().into_iter().flatten().map(read).collect()
    }

    pub fn raw(&self, name: &str) -> Option<Raw> {
        self.servers()?.get(name).cloned().map(Raw)
    }

    /// Adds a server, or replaces the one with that name.
    pub fn put(&self, name: &str, link: &Link) -> Result<Self, ServerError> {
        let mut entry = self.store.words.write(link).map_err(ServerError::Cannot)?;
        if self.path.len() == 2 {
            // OpenCode's newer format. It reads this shape as well.
            entry["disabled"] = false.into();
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
        let (key, off) = if self.path.len() == 2 {
            ("disabled", true)
        } else {
            (key, off)
        };
        entry[key] = (if on { !off } else { off }).into();
        self.set(name, Some(entry))
    }

    fn set(&self, name: &str, entry: Option<Json>) -> Result<Self, ServerError> {
        if entry.is_none() && self.raw(name).is_none() {
            return Err(ServerError::NoSuchServer(name.into()));
        }
        let text = if self.store.words.is_toml() {
            self.set_toml(name, entry.as_ref())?
        } else {
            self.set_json(name, entry.as_ref())?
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
            place = map
                .entry(key.clone())
                .or_insert_with(|| Json::Object(Map::new()));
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
        let section = document.entry(&self.path[0]).or_insert_with(|| {
            let mut table = Table::new();
            table.set_implicit(true);
            Item::Table(table)
        });
        let servers = section.as_table_like_mut().ok_or_else(unexpected)?;
        match entry {
            None => {
                servers.remove(name);
            }
            Some(entry) => {
                let new = toml::to_string(entry).map_err(|_| unexpected())?;
                let mut new: DocumentMut = new.parse().map_err(|_| unexpected())?;
                if let Some(entry) = entry.as_object() {
                    let order: Vec<&str> = ordered(entry).into_iter().map(String::as_str).collect();
                    let place = |key: &toml_edit::Key| order.iter().position(|o| *o == key.get());
                    new.sort_values_by(|a, _, b, _| place(a).cmp(&place(b)));
                }
                match servers.get_mut(name).and_then(Item::as_table_like_mut) {
                    Some(known) => {
                        let old: Vec<String> =
                            known.iter().map(|(key, _)| key.to_string()).collect();
                        for key in old {
                            if !new.contains_key(&key) {
                                known.remove(&key);
                            }
                        }
                        let before = self.raw(name);
                        for (key, item) in new.iter() {
                            // What stays the same keeps its layout.
                            let same = before
                                .as_ref()
                                .is_some_and(|raw| raw.0.get(key) == entry.get(key));
                            if !same {
                                known.insert(key, item.clone());
                            }
                        }
                    }
                    None => {
                        servers.insert(name, Item::Table(new.as_table().clone()));
                    }
                }
            }
        }
        Ok(document.to_string())
    }

    fn unreadable(&self) -> ServerError {
        unreadable(self.store.words)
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
fn ordered(map: &Map<String, Json>) -> Vec<&String> {
    const FIRST: &[&str] = &["type", "transport", "command", "args", "url"];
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
    ServerError::Unreadable(if words.is_toml() { "TOML" } else { "JSON" })
}

pub(crate) fn parse(words: Words, text: &str) -> Result<Json, ServerError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim().is_empty() {
        return Ok(Json::Object(Map::new()));
    }
    let all = if words.is_toml() {
        // Dates become text, which is enough to compare them.
        let table: toml::Table = text.parse().map_err(|_| unreadable(words))?;
        serde_json::to_value(table).map_err(|_| unreadable(words))?
    } else {
        let root = CstRootNode::parse(text, &options()).map_err(|_| unreadable(words))?;
        root.to_serde_value().ok_or(unreadable(words))?
    };
    if all.is_object() {
        Ok(all)
    } else {
        Err(unreadable(words))
    }
}

/// Without the folder of servers if it is empty: TOML does not write those.
fn tidy(all: &Json, path: &[String]) -> Json {
    let mut all = all.clone();
    if let [first, rest @ ..] = path
        && let Some(map) = all.as_object_mut()
        && let Some(inside) = map.get(first).map(|inside| tidy(inside, rest))
    {
        if inside.as_object().is_some_and(Map::is_empty) {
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

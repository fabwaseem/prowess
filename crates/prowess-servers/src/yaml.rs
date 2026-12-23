// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Changing one value in YAML and leaving every other line as it is.
//!
//! This knows only the plain way of writing: one key per line, and what is
//! inside further to the right. Whoever calls it reads the result again and
//! compares, so anything unusual is refused and never guessed.

use serde_json::{Map, Value as Json};
use std::ops::Range;

pub(crate) fn parse(text: &str) -> Option<Json> {
    if text.trim().is_empty() {
        return Some(Json::Object(Map::new()));
    }
    let all: Json = serde_saphyr::from_str(text).ok()?;
    // Only comments.
    if all.is_null() {
        return Some(Json::Object(Map::new()));
    }
    Some(all)
}

struct Child {
    key: String,
    /// Its own line and everything inside.
    lines: Range<usize>,
    /// What follows the key on its line.
    rest: String,
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn says_nothing(line: &str) -> bool {
    let line = line.trim();
    line.is_empty() || line.starts_with('#')
}

/// The key at the start of a line, and what follows it.
fn split(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    let (key, rest) = match line.chars().next()? {
        quote @ ('"' | '\'') => {
            let end = line[1..].find(quote)? + 1;
            let inside = &line[1..end];
            // Escapes are refused, not understood.
            if inside.contains('\\') {
                return None;
            }
            (inside, line[end + 1..].strip_prefix(':')?)
        }
        // A list, a link, a tag or a text in another way.
        '{' | '[' | '&' | '*' | '!' | '|' | '>' | '%' | '@' | '`' | '?' => return None,
        _ => match line.split_once(": ") {
            Some(parts) => parts,
            None => (line.strip_suffix(':')?, ""),
        },
    };
    Some((key.trim_end().into(), rest.trim().into()))
}

/// The keys in some lines, or `None` if they are written in another way.
fn children(lines: &[String], within: Range<usize>) -> Option<Vec<Child>> {
    let mut all: Vec<Child> = Vec::new();
    let mut column = None;
    let mut last = within.start;
    for at in within {
        let line = &lines[at];
        if says_nothing(line) {
            continue;
        }
        let here = indent(line);
        let column = *column.get_or_insert(here);
        if here < column {
            return None;
        }
        if here == column && !(line.starts_with("---") || line.trim_start().starts_with("- ")) {
            if let Some(before) = all.last_mut() {
                before.lines.end = last + 1;
            }
            let (key, rest) = split(line)?;
            let lines = at..at + 1;
            all.push(Child { key, lines, rest });
        } else if all.is_empty() && !line.starts_with("---") {
            return None;
        }
        last = at;
    }
    if let Some(before) = all.last_mut() {
        before.lines.end = last + 1;
    }
    Some(all)
}

/// Sets, or removes, what `path` leads to. `None` if the text is written in a
/// way that this cannot change.
pub(crate) fn set(text: &str, path: &[&str], value: Option<&Json>) -> Option<String> {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(String::from).collect();
    if let Some(last) = lines.last_mut()
        && !last.ends_with('\n')
    {
        last.push_str(end);
    }
    let mut within = 0..lines.len();
    let mut column = 0;
    let (key, above) = path.split_last()?;
    for (depth, step) in above.iter().enumerate() {
        let found = children(&lines, within.clone())?;
        let Some(child) = found.into_iter().find(|child| child.key == *step) else {
            value?;
            // Everything from here on is new.
            let mut new = value?.clone();
            for key in path[depth + 1..].iter().rev() {
                new = Json::Object(Map::from_iter([((*key).to_string(), new)]));
            }
            let at = end_of(&lines, &within);
            insert(&mut lines, at, column, step, &new, end);
            return Some(lines.concat());
        };
        let own = child.lines.start;
        let plain = child.rest.split(" #").next().unwrap_or_default().trim();
        if !(plain.is_empty() || plain.starts_with('#')) {
            if !matches!(plain, "{}" | "null" | "~") {
                return None;
            }
            // An empty one. It gets its content below.
            let start = " ".repeat(indent(&lines[own]));
            lines[own] = format!("{start}{}:{end}", word(step));
        }
        within = own + 1..child.lines.end;
        let first = lines[within.clone()]
            .iter()
            .find(|line| !says_nothing(line));
        column = first.map_or(indent(&lines[own]) + 2, |line| indent(line));
    }
    let found = children(&lines, within.clone())?;
    let known = found.iter().find(|child| child.key == *key);
    match (known, value) {
        (Some(known), Some(value)) => {
            lines.drain(known.lines.clone());
            insert(&mut lines, known.lines.start, column, key, value, end);
        }
        (Some(known), None) => {
            lines.drain(known.lines.clone());
            if found.len() == 1 && within.start > 0 {
                let own = &mut lines[within.start - 1];
                let bare = own.trim_end().len();
                own.insert_str(bare, " {}");
            }
        }
        (None, Some(value)) => {
            let at = end_of(&lines, &within);
            insert(&mut lines, at, column, key, value, end);
        }
        (None, None) => {}
    }
    Some(lines.concat())
}

/// After the last line that says something: what follows belongs to the next.
fn end_of(lines: &[String], within: &Range<usize>) -> usize {
    let last = lines[within.clone()]
        .iter()
        .rposition(|line| !says_nothing(line));
    match last {
        Some(last) => within.start + last + 1,
        None if within.start == 0 => within.end,
        None => within.start,
    }
}

fn insert(lines: &mut Vec<String>, at: usize, column: usize, key: &str, value: &Json, end: &str) {
    let mut new = Vec::new();
    write(&mut new, column, key, value);
    lines.splice(at..at, new.into_iter().map(|line| line + end));
}

/// Keys as people write them, if nothing can be mistaken.
fn word(key: &str) -> String {
    let usual = |c: char| c.is_ascii_alphanumeric() || "_-".contains(c);
    let starts = key.starts_with(|c: char| c.is_ascii_alphabetic());
    let other = ["true", "false", "null", "yes", "no", "on", "off", "y", "n"];
    if starts && key.chars().all(usual) && !other.contains(&key.to_lowercase().as_str()) {
        key.into()
    } else {
        Json::from(key).to_string()
    }
}

fn write(lines: &mut Vec<String>, column: usize, key: &str, value: &Json) {
    let start = format!("{}{}:", " ".repeat(column), word(key));
    match value {
        Json::Object(map) if !map.is_empty() => {
            lines.push(start);
            for key in crate::file::ordered(map) {
                write(lines, column + 2, key, &map[key]);
            }
        }
        // What is JSON is also YAML.
        _ => lines.push(format!("{start} {value}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const TEXT: &str = "# mine\nmodel: a # why\nservers:\n  # first\n  one:\n    cmd: x\n    # keep\n    args:\n    - a\n    - b\n\n  'two x':\n    cmd: \"y: z\"\n\n# after\nother:\n- 1\n";

    #[test]
    fn changes_one_thing_and_keeps_the_rest() {
        let set = |text: &str, path: &[&str], value| set(text, path, value).expect("can change");
        let new = json!({"cmd": "n", "args": ["-y"], "env": {"A B": "1"}});
        let added = set(TEXT, &["servers", "new"], Some(&new));
        let all = parse(&added).expect("readable");
        assert_eq!(all["servers"]["new"], new);
        assert_eq!(all["other"], json!([1]));
        assert_eq!(set(&added, &["servers", "new"], None), TEXT);

        let off = set(TEXT, &["servers", "one", "live"], Some(&json!(false)));
        assert_eq!(off.replace("    live: false\n", ""), TEXT);
        let none = json!([]);
        let changed = set(TEXT, &["servers", "one", "args"], Some(&none));
        assert!(changed.contains("# keep\n    args: []\n\n  'two x'"));
        let gone = set(TEXT, &["servers", "two x"], None);
        assert!(!gone.contains("two x") && gone.contains("\n# after\nother:"));
    }

    #[test]
    fn starts_and_empties_a_section() {
        let set = |text: &str, path: &[&str], value| set(text, path, value).expect("can change");
        let new = json!({"cmd": "n"});
        for text in [
            "",
            "a: 1",
            "a: 1\r\nservers: {}\r\n",
            "servers:\n",
            "servers: null # x\n",
            "# only\n",
        ] {
            let full = set(text, &["servers", "yes"], Some(&new));
            assert_eq!(
                parse(&full).expect("readable")["servers"],
                json!({"yes": new}),
                "{full}"
            );
            assert!(!text.contains('\r') || !full.replace("\r\n", "").contains('\n'));
            let empty = set(&full, &["servers", "yes"], None);
            assert_eq!(
                parse(&empty).expect("readable")["servers"],
                json!({}),
                "{empty}"
            );
        }
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        for text in [
            "servers: {a: {cmd: x}}\n",
            "servers: &x\n  a: 1\n",
            "{servers: {}}\n",
        ] {
            assert_eq!(
                set(text, &["servers", "b"], Some(&json!(1))),
                None,
                "{text}"
            );
        }
    }
}

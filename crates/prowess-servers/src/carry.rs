// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! A server for another computer: without its keys, and not at all if it
//! could not work there.

use crate::check::{KEY, TELLING};
use crate::{Link, Value};
use std::collections::{BTreeMap, BTreeSet};

/// From this length on, letters mixed with digits are taken for a key.
const RANDOM: usize = 16;

impl Link {
    /// The same server with a variable in place of every value that is not
    /// known to be harmless, and the names of those variables. `Err` says why
    /// it cannot be carried.
    pub fn carried(&self, name: &str) -> Result<(Self, BTreeSet<String>), &'static str> {
        const PRIVATE: &str = "it has what looks like a key in its command or address";
        let mut asked = BTreeSet::new();
        let mut link = self.itself().into_owned();
        match &mut link {
            Self::Local {
                command,
                args,
                env,
                cwd,
            } => {
                let words = || args.iter().chain([&*command]);
                if cwd.is_some() || words().any(|word| is_place(word)) {
                    return Err("it uses files of this computer");
                }
                if words().any(|word| is_private(word)) || gives_key(args) {
                    return Err(PRIVATE);
                }
                cover(env, &mut asked, |key| variable(&[key]));
            }
            Self::Http { url, headers } | Self::Sse { url, headers } => {
                if is_private(url) {
                    return Err(PRIVATE);
                }
                cover(headers, &mut asked, |key| {
                    let key = if key.eq_ignore_ascii_case("authorization") {
                        "token"
                    } else {
                        key
                    };
                    variable(&[name, key])
                });
            }
        }
        // The checks above see more, but this is what everything else goes by.
        if link.has_plain_key() {
            return Err(PRIVATE);
        }
        Ok((link, asked))
    }
}

/// Replaces values, and keeps words such as `Bearer` before them.
fn cover(
    values: &mut BTreeMap<String, Value>,
    asked: &mut BTreeSet<String>,
    variable: impl Fn(&str) -> String,
) {
    for (key, value) in values {
        let text = value.expose();
        if is_harmless(key, text) {
            continue;
        }
        let scheme = text.split_once(' ').map(|(first, _)| first);
        let scheme = scheme.filter(|word| {
            let known = ["bearer", "basic", "token"];
            known.contains(&word.to_lowercase().as_str())
        });
        let name = variable(key);
        let new = match scheme {
            Some(scheme) => format!("{scheme} ${{{name}}}"),
            None => format!("${{{name}}}"),
        };
        *value = Value::new(new);
        asked.insert(name);
    }
}

fn variable(parts: &[&str]) -> String {
    let usable = |c: char| if c.is_ascii_alphanumeric() { c } else { '_' };
    let name: String = parts.join("_").chars().map(usable).collect();
    let name = name.to_ascii_uppercase();
    // A name cannot start with a digit.
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{name}")
    } else {
        name
    }
}

/// Nothing but variables, or a short setting under a name that promises no
/// key. Whatever is in doubt counts as a key.
fn is_harmless(key: &str, text: &str) -> bool {
    let mut rest = text.to_string();
    while let Some(start) = rest.find("${") {
        let Some(end) = rest[start..].find('}') else {
            return false;
        };
        // `${NAME:-key}` has the key in it.
        if rest[start..start + end].contains(":-") {
            return false;
        }
        rest.replace_range(start..=start + end, "");
    }
    let rest = rest.trim().to_lowercase();
    if rest.is_empty()
        || (rest != text.to_lowercase() && ["bearer", "basic", "token"].contains(&rest.as_str()))
    {
        return true;
    }
    let setting = rest.len() <= 12
        && (rest.bytes().all(|b| b.is_ascii_digit()) && rest.len() <= 5
            || rest.bytes().all(|b| b.is_ascii_lowercase()));
    setting && !TELLING.is_match(key)
}

fn is_private(word: &str) -> bool {
    let word = word.trim();
    if KEY.is_match(word) || has_random(word) {
        return true;
    }
    // `KEY=value`, also as a part of an address.
    word.split(['?', '&', ' ']).any(|part| {
        let pair = part.split_once('=');
        pair.is_some_and(|(name, value)| {
            TELLING.is_match(name) && !value.is_empty() && !value.starts_with("${")
        })
    })
}

/// `--api-key` and then the key.
fn gives_key(args: &[String]) -> bool {
    args.windows(2).any(|pair| {
        let option = pair[0].starts_with('-') && !pair[0].contains('=');
        option && TELLING.is_match(&pair[0]) && !pair[1].starts_with(['-', '$'])
    })
}

/// Addresses that are themselves the key have such a part.
fn has_random(word: &str) -> bool {
    // An exact version of a package is no secret.
    let word = word.split_once("@sha256:").map_or(word, |(name, _)| name);
    let mut commit = false;
    for part in word.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
        let after_at = std::mem::replace(&mut commit, part.ends_with('@'));
        let part = part.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
        let pinned = after_at && part.len() == 40 && part.bytes().all(|b| b.is_ascii_hexdigit());
        let digits = part.bytes().any(|b| b.is_ascii_digit());
        let letters = part.bytes().any(|b| b.is_ascii_alphabetic());
        if part.len() >= RANDOM && digits && letters && !pinned {
            return true;
        }
    }
    is_uuid_in(word)
}

fn is_uuid_in(word: &str) -> bool {
    word.split(['/', '=', '?', '&', '.', ':']).any(|part| {
        let lengths: Vec<usize> = part.split('-').map(str::len).collect();
        lengths == [8, 4, 4, 4, 12] && part.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
    })
}

/// A file or folder of one computer. `/c` is an option of `cmd`.
fn is_place(word: &str) -> bool {
    let word = word.rsplit_once('=').map_or(word, |(_, value)| value);
    let bytes = word.as_bytes();
    let drive = bytes.len() > 2 && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/');
    let starts = ["~", "./", "../", ".\\", "..\\", "\\\\", "file:"];
    drive
        || (word.starts_with('/') && word.len() > 2)
        || starts.iter().any(|start| word.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(args: &[&str], env: &[(&str, &str)]) -> Link {
        Link::Local {
            command: "npx".into(),
            args: args.iter().map(ToString::to_string).collect(),
            env: env
                .iter()
                .map(|(key, text)| (key.to_string(), Value::new(*text)))
                .collect(),
            cwd: None,
        }
    }

    fn web(url: &str, header: &str) -> Link {
        Link::Http {
            url: url.into(),
            headers: [("Authorization".to_string(), Value::new(header))].into(),
        }
    }

    #[test]
    fn only_harmless_values_are_carried() {
        let link = local(
            &["-y", "a@1.0.0"],
            &[
                ("LEVEL", "debug"),
                ("PORT", "8080"),
                ("MINE", "${MINE}"),
                ("DEFAULT", "${A:-hunter2}"),
                ("PASSWORD", "hunter"),
                ("ACCOUNT", "Waseem-77"),
            ],
        );
        let (carried, asked) = link.carried("x").unwrap();
        let asked: Vec<_> = asked.iter().map(String::as_str).collect();
        assert_eq!(asked, ["ACCOUNT", "DEFAULT", "PASSWORD"]);
        let text = carried.to_toml().unwrap().to_string();
        assert!(text.contains("debug") && text.contains("8080"), "{text}");
        for private in ["hunter", "Waseem-77"] {
            assert!(!text.contains(private), "{text}");
        }
    }

    #[test]
    fn a_header_keeps_its_first_word() {
        let (link, asked) = web("https://a.example/mcp", "Bearer abc")
            .carried("my-app")
            .unwrap();
        assert_eq!(link, web("https://a.example/mcp", "Bearer ${MY_APP_TOKEN}"));
        assert!(asked.contains("MY_APP_TOKEN"));
        let fine = web("https://a.example/mcp", "Bearer ${T}");
        assert_eq!(fine.carried("x").unwrap(), (fine, BTreeSet::new()));
        // Only a word that is there alone, without a variable, may be the key.
        assert_eq!(
            web("https://a.example", "token")
                .carried("x")
                .unwrap()
                .1
                .len(),
            1
        );
    }

    #[test]
    fn what_cannot_be_cleaned_is_refused() {
        for args in [
            &["--api-key", "abc"][..],
            &["API_KEY=abc"],
            &["--token=abc"],
            &["/home/me/server.js"],
            &["C:\\Users\\me\\server.js"],
            &["--dir=~/notes"],
            &["https://a.example/s/a1b2c3d4e5f6a7b8c9/mcp"],
        ] {
            assert!(local(args, &[]).carried("x").is_err(), "{args:?}");
        }
        for url in [
            "https://a.example/123e4567-e89b-12d3-a456-426614174000/mcp",
            "https://me:pass@a.example/mcp",
            "https://a.example/mcp?key=abc",
        ] {
            assert!(web(url, "").carried("x").is_err(), "{url}");
        }
        let pinned = format!("git+https://github.com/o/r@{}", "a1".repeat(20));
        for args in [
            &[
                "/c",
                "npx",
                "-y",
                "@modelcontextprotocol/server-github@2025.4.8",
            ][..],
            &[&pinned],
            &["--api-key", "${KEY}"],
        ] {
            assert!(local(args, &[]).carried("x").is_ok(), "{args:?}");
        }
    }
}

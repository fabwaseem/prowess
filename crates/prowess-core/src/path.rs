// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Validation of paths that come from untrusted sources.
//!
//! The rules are the union of what Windows, macOS and Linux need, applied on
//! every platform, so a skill that installs on one installs on all of them.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("unsafe path `{path}`: {reason}")]
pub struct PathError {
    pub path: String,
    pub reason: &'static str,
}

const MAX_PATH: usize = 400;

/// Accepts only relative, `/`-separated paths that mean the same thing on
/// every supported operating system.
pub fn check_relative_path(path: &str) -> Result<(), PathError> {
    let fail = |reason| {
        Err(PathError {
            path: path.escape_debug().to_string(),
            reason,
        })
    };
    if path.is_empty() {
        return fail("it is empty");
    }
    if path.len() > MAX_PATH {
        return fail("it is too long");
    }
    if path.starts_with('/') {
        return fail("it is absolute");
    }
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return fail("it contains an empty, `.` or `..` component");
        }
        if part
            .chars()
            .any(|c| c.is_control() || "\\:*?\"<>|".contains(c))
        {
            return fail("it contains a character that is not portable");
        }
        if part.ends_with('.') || part.ends_with(' ') {
            return fail("a component ends with a dot or space");
        }
        if is_windows_device(part) {
            return fail("a component is a reserved Windows device name");
        }
    }
    Ok(())
}

fn is_windows_device(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).trim_end();
    let upper = stem.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!(
                (chars.next(), chars.next()),
                (Some('0'..='9' | '¹' | '²' | '³'), None)
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::path::{Component, Path};

    #[test]
    fn accepts_ordinary_paths() {
        for ok in [
            "SKILL.md",
            "scripts/run.py",
            "a b/ç.md",
            "console/x",
            ".hidden",
        ] {
            assert_eq!(check_relative_path(ok), Ok(()), "{ok}");
        }
    }

    #[test]
    fn rejects_dangerous_paths() {
        for bad in [
            "",
            "/etc/passwd",
            "../x",
            "a/../../x",
            "a//b",
            "./a",
            "a\\..\\b",
            "C:/x",
            "a:stream",
            "nul",
            "NUL.txt",
            "com1",
            "x/LPT9.md",
            "trailing.",
            "trailing ",
            "a\nb",
            "a\0b",
        ] {
            assert!(check_relative_path(bad).is_err(), "{bad:?} was accepted");
        }
    }

    proptest! {
        #[test]
        fn accepted_paths_never_escape(path in "[a-zA-Z./\\\\: ]{0,24}") {
            if check_relative_path(&path).is_ok() {
                prop_assert!(Path::new(&path)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_))));
            }
        }
    }
}

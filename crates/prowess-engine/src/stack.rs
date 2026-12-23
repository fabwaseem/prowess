// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What a project is built with, read from its own files.
//!
//! Every answer names the file it came from. Nothing is guessed from source
//! code, and nothing is executed.

use crate::error::{EngineError, IoContext};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Something the project uses. `word` is what to search for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Technology {
    pub word: &'static str,
    pub evidence: String,
}

/// Files that show a technology by being there.
const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "rust"),
    ("go.mod", "golang"),
    ("pyproject.toml", "python"),
    ("requirements.txt", "python"),
    ("Gemfile", "ruby"),
    ("composer.json", "php"),
    ("pom.xml", "java"),
    ("build.gradle.kts", "kotlin"),
    ("Package.swift", "swift"),
    ("pubspec.yaml", "flutter"),
    ("tsconfig.json", "typescript"),
    ("Dockerfile", "docker"),
    ("docker-compose.yml", "docker"),
    ("compose.yaml", "docker"),
    ("main.tf", "terraform"),
    ("Chart.yaml", "kubernetes"),
    ("playwright.config.ts", "playwright"),
];

/// Packages worth a search, and the word to search for.
const PACKAGES: &[(&str, &str)] = &[
    ("react", "react"),
    ("next", "nextjs"),
    ("vue", "vue"),
    ("svelte", "svelte"),
    ("astro", "astro"),
    ("@angular/core", "angular"),
    ("react-native", "react native"),
    ("expo", "expo"),
    ("electron", "electron"),
    ("tailwindcss", "tailwind"),
    ("three", "threejs"),
    ("playwright", "playwright"),
    ("@playwright/test", "playwright"),
    ("vitest", "vitest"),
    ("jest", "jest"),
    ("prisma", "prisma"),
    ("@supabase/supabase-js", "supabase"),
    ("stripe", "stripe"),
    ("django", "django"),
    ("flask", "flask"),
    ("fastapi", "fastapi"),
    ("pytest", "pytest"),
    ("pandas", "pandas"),
    ("torch", "pytorch"),
    ("tauri", "tauri"),
    ("axum", "axum"),
    ("bevy", "bevy"),
];

pub fn technologies(root: &Path) -> Result<Vec<Technology>, EngineError> {
    let mut found: BTreeMap<&'static str, String> = BTreeMap::new();
    for (file, word) in FILES {
        if root.join(file).is_file() {
            found.entry(word).or_insert_with(|| (*file).into());
        }
    }
    for file in [
        "package.json",
        "Cargo.toml",
        "pyproject.toml",
        "requirements.txt",
    ] {
        let path = root.join(file);
        if !path.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&path).at("read", &path)?;
        let names = packages(file, &text);
        for (package, word) in PACKAGES {
            if names.iter().any(|name| name == package) {
                let evidence = format!("{package} in {file}");
                found.entry(word).or_insert(evidence);
            }
        }
    }
    let found = found.into_iter();
    Ok(found
        .map(|(word, evidence)| Technology { word, evidence })
        .collect())
}

/// Direct dependencies. A file that cannot be parsed names none.
fn packages(file: &str, text: &str) -> Vec<String> {
    let keys = |table: Option<&toml::Value>| -> Vec<String> {
        let table = table.and_then(toml::Value::as_table);
        table
            .map(|t| t.keys().cloned().collect())
            .unwrap_or_default()
    };
    match file {
        "package.json" => {
            let json: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            let groups = ["dependencies", "devDependencies"].into_iter();
            groups
                .filter_map(|group| json.get(group)?.as_object())
                .flat_map(|group| group.keys().cloned())
                .collect()
        }
        "requirements.txt" => text.lines().filter_map(requirement).collect(),
        _ => {
            let toml: toml::Table = text.parse().unwrap_or_default();
            let project = toml.get("project");
            let listed = project.and_then(|p| p.get("dependencies")?.as_array());
            let listed = listed.into_iter().flatten();
            let mut names: Vec<String> = listed
                .filter_map(|item| requirement(item.as_str()?))
                .collect();
            names.extend(keys(toml.get("dependencies")));
            names.extend(keys(toml.get("dev-dependencies")));
            let workspace = toml.get("workspace");
            names.extend(keys(workspace.and_then(|w| w.get("dependencies"))));
            let poetry = toml.get("tool").and_then(|tool| tool.get("poetry"));
            names.extend(keys(poetry.and_then(|p| p.get("dependencies"))));
            names
        }
    }
}

/// The name in a line such as `Django[argon2]>=5 # web`.
fn requirement(line: &str) -> Option<String> {
    let end = line.find(|c: char| !c.is_ascii_alphanumeric() && !"-_.".contains(c));
    let name = &line[..end.unwrap_or(line.len())];
    (!name.is_empty() && !name.starts_with('-')).then(|| name.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_what_is_declared_and_says_where() {
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| std::fs::write(dir.path().join(name), text).unwrap();
        write(
            "package.json",
            r#"{"dependencies":{"next":"15"},"devDependencies":{"vitest":"1"}}"#,
        );
        write(
            "requirements.txt",
            "# django\n-r other.txt\nFastAPI[all]>=1\nflask-cors\n",
        );
        write("Cargo.toml", "[workspace.dependencies]\naxum = \"1\"\n");
        write("pyproject.toml", "not toml at all");
        let found = technologies(dir.path()).unwrap();
        let found: Vec<_> = found
            .iter()
            .map(|t| (t.word, t.evidence.as_str()))
            .collect();
        let expected = [
            ("axum", "axum in Cargo.toml"),
            ("fastapi", "fastapi in requirements.txt"),
            ("nextjs", "next in package.json"),
            ("python", "pyproject.toml"),
            ("rust", "Cargo.toml"),
            ("vitest", "vitest in package.json"),
        ];
        assert_eq!(found, expected);
    }
}

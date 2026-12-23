// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Skills that a server brings: the extension `io.modelcontextprotocol/skills`.
//! The server can change them at any time, so what is read here only says
//! what they are now.

use super::Trouble;
use super::session::{Fault, Session};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use prowess_core::{FileSet, Limits, SKILL_FILE, Skill, sha256_hex};
use serde::Serialize;
use serde_json::{Value, json};

pub(super) const EXTENSION: &str = "io.modelcontextprotocol/skills";
const MOST_SKILLS: usize = 200;
/// What the specification tells servers to stay below.
pub(super) const LIMITS: Limits = Limits {
    max_files: 512,
    max_file_bytes: 16 * 1024 * 1024,
    max_total_bytes: 16 * 1024 * 1024,
};
const MOST_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Default, Serialize)]
pub struct ServedSkill {
    pub uri: String,
    pub name: String,
    pub description: String,
    /// Made anew each time, so there is nothing to compare it with.
    pub dynamic: bool,
    /// Stands for all its files as announced. `None` if it is dynamic.
    pub fingerprint: Option<String>,
    #[serde(skip)]
    pub files: FileSet,
    /// What is wrong with it, or why not all of it was read.
    pub problems: Vec<String>,
}

pub(super) fn read(session: &mut Session) -> Result<(Vec<ServedSkill>, Vec<String>), Trouble> {
    let (entries, whole) = session.list("skills/list", "skills", MOST_SKILLS)?;
    let mut notes = vec![
        "A server does not have to list all its skills, so there may be more than these.".into(),
    ];
    if !whole {
        notes.push(format!(
            "It lists more than {MOST_SKILLS} skills. The rest was not checked."
        ));
    }
    let mut left = MOST_BYTES;
    let mut skills = Vec::new();
    for entry in &entries {
        let mut skill = ServedSkill::announced(entry);
        let wanted = skill.wanted(entry);
        for file in wanted {
            if !session.has_time() || left == 0 {
                skill
                    .problems
                    .push("Not all its files were read, because there are too many.".into());
                break;
            }
            match skill.load(session, &file) {
                Ok(read) => left = left.saturating_sub(read),
                Err(Fault::Trouble(trouble)) => return Err(trouble),
                Err(fault) => {
                    let why = Trouble::from(fault);
                    skill
                        .problems
                        .push(format!("`{}` could not be read: {why}.", file.path));
                }
            }
        }
        skill.compare(entry);
        skills.push(skill);
    }
    Ok((skills, notes))
}

struct Wanted {
    uri: String,
    path: String,
    digest: Option<String>,
    size: Option<u64>,
}

impl ServedSkill {
    fn announced(entry: &Value) -> Self {
        let field = |name: &str| {
            let value = entry.get("frontmatter").and_then(|all| all.get(name));
            value.and_then(Value::as_str).unwrap_or_default()
        };
        let uri = entry.get("uri").and_then(Value::as_str).unwrap_or_default();
        let name = field("name");
        Self {
            uri: uri.into(),
            name: if name.is_empty() { uri } else { name }.into(),
            description: field("description").into(),
            ..Self::default()
        }
    }

    /// The files to read. What cannot belong to the skill is a problem.
    fn wanted(&mut self, entry: &Value) -> Vec<Wanted> {
        let Some(root) = self
            .uri
            .strip_suffix(SKILL_FILE)
            .filter(|root| root.ends_with('/'))
        else {
            self.problems
                .push("Its address does not end in SKILL.md.".into());
            return Vec::new();
        };
        let root = root.to_string();
        let Some(Value::Array(files)) = entry.get("resources") else {
            self.dynamic = entry.get("resources").is_some_and(|how| how == "dynamic");
            if !self.dynamic {
                self.problems
                    .push("The server does not say which files it has.".into());
            }
            return vec![Wanted {
                uri: self.uri.clone(),
                path: SKILL_FILE.into(),
                digest: None,
                size: None,
            }];
        };
        let mut wanted = Vec::new();
        let mut print = Vec::new();
        for file in files.iter().take(LIMITS.max_files) {
            let text = |key: &str| file.get(key).and_then(Value::as_str);
            let uri = text("uri").unwrap_or_default();
            let digest = text("digest").unwrap_or_default();
            print.push(format!("{uri} {digest}"));
            let Some(path) = uri.strip_prefix(&root) else {
                self.problems.push(format!(
                    "`{uri}` is not inside the skill, and was not read."
                ));
                continue;
            };
            wanted.push(Wanted {
                uri: uri.into(),
                path: path.into(),
                digest: Some(digest.trim_start_matches("sha256:").to_ascii_lowercase()),
                size: file.get("size").and_then(Value::as_u64),
            });
        }
        if files.len() > LIMITS.max_files {
            let note = format!(
                "It has more than {} files. The rest was not read.",
                LIMITS.max_files
            );
            self.problems.push(note);
            print.push(files.len().to_string());
        }
        if !wanted.iter().any(|file| file.path == SKILL_FILE) {
            self.problems
                .push("SKILL.md is missing in the list of its files.".into());
        }
        print.sort();
        self.fingerprint = Some(sha256_hex(print.join("\n").as_bytes()));
        wanted
    }

    /// Returns how many bytes it had.
    fn load(&mut self, session: &mut Session, file: &Wanted) -> Result<u64, Fault> {
        let answer = session.ask("resources/read", json!({ "uri": file.uri }))?;
        let content = answer.get("contents").and_then(|contents| contents.get(0));
        let text = |key: &str| content.and_then(|content| content.get(key)?.as_str());
        let bytes = match (text("text"), text("blob")) {
            (Some(text), _) => text.as_bytes().to_vec(),
            (None, Some(blob)) => STANDARD.decode(blob).unwrap_or_default(),
            (None, None) => Vec::new(),
        };
        let size = bytes.len() as u64;
        let as_said = file
            .digest
            .as_ref()
            .is_none_or(|digest| *digest == sha256_hex(&bytes))
            && file.size.is_none_or(|said| said == size);
        if !as_said {
            let note = format!("`{}` is not what the server announced.", file.path);
            self.problems.push(note);
        }
        if let Err(error) = self.files.insert(&file.path, bytes, false, &LIMITS) {
            self.problems
                .push(format!("`{}` was not checked: {error}.", file.path));
        }
        Ok(size)
    }

    /// An agent shows and matches what was announced, and then reads the file.
    fn compare(&mut self, entry: &Value) {
        let Some(file) = self.files.get(SKILL_FILE) else {
            return;
        };
        match Skill::parse(&file.bytes) {
            Ok(skill) => {
                let said = entry.get("frontmatter").and_then(Value::as_object);
                if said.is_none_or(|said| *said != skill.fields) {
                    let note = "Its name, description or settings are not those that the server announced.";
                    self.problems.push(note.into());
                }
            }
            Err(error) => self
                .problems
                .push(format!("SKILL.md cannot be used: {error}.")),
        }
    }
}

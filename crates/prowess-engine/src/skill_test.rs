// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Does a skill start when it should? Claude Code is asked, with nothing but
//! the names and descriptions of the skills that it has here. The skills
//! themselves are not there, so nothing in them can be run.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::ops::parallel;
use prowess_agents::{Scope, find, find_program};
use prowess_core::{SKILL_FILE, Skill};
use prowess_servers::covered;
use prowess_source::run;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const AGENT: &str = "claude-code";
const WAIT: Duration = Duration::from_secs(120);
/// Each one is a paid question.
pub const MOST_QUESTIONS: usize = 60;
const LONGEST_REQUEST: usize = 10_000;
const LONGEST_ANSWER: usize = 300;

/// A request as a person would write it. The names are those of the files
/// that `skill-creator` of Anthropic makes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Case {
    #[serde(rename = "query")]
    pub request: String,
    #[serde(rename = "should_trigger")]
    pub should: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Tried {
    #[serde(flatten)]
    pub case: Case,
    /// How often it started.
    pub started: usize,
    pub times: usize,
    /// Other skills that started instead.
    pub others: Vec<String>,
    /// The start of what it said when no skill started.
    pub said: Option<String>,
    /// Why it could not be tried.
    pub failed: Option<String>,
}

impl Tried {
    /// More often right than wrong.
    pub fn is_right(&self) -> bool {
        self.failed.is_none() && (self.started * 2 > self.times) == self.case.should
    }
}

/// What will be asked.
#[derive(Debug, Clone, Serialize)]
pub struct SkillTest {
    pub skill: String,
    pub cases: Vec<Case>,
    pub times: usize,
    /// Skills that it has the choice between, with this one.
    pub choice: usize,
    #[serde(skip)]
    skills: BTreeMap<String, String>,
}

/// All that an agent knows before it starts a skill.
fn cover(name: &str, skill: &Skill) -> Option<String> {
    if skill.fields.get("disable-model-invocation") == Some(&Value::Bool(true)) {
        return None;
    }
    // A JSON string is also a YAML string, whatever is in it.
    let line = |key: &str, text: &str| format!("{key}: {}\n", Value::from(text));
    let mut text = String::from("---\n");
    text += &line("name", name);
    text += &line("description", &skill.description);
    if let Some(when) = skill.text_field("when_to_use") {
        text += &line("when_to_use", &when);
    }
    Some(text + "---\n\nThis is a test. Say that you have started this skill, and stop.\n")
}

fn covers_in(root: &Path, into: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let bytes = fs::read(entry.path().join(SKILL_FILE));
        let skill = bytes.ok().and_then(|bytes| Skill::parse(&bytes).ok());
        if let Some(text) = skill.and_then(|skill| cover(&name, &skill)) {
            into.insert(name, text);
        }
    }
}

/// Which skill it started, if any, and what it said.
fn understood(output: &[u8]) -> Result<(Option<String>, String), String> {
    let mut said = String::new();
    let mut problem = None;
    let mut ended = false;
    for line in String::from_utf8_lossy(output).lines() {
        let Ok(line) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        for part in line["message"]["content"].as_array().into_iter().flatten() {
            if line["type"] != "assistant" {
                continue;
            }
            if part["type"] == "tool_use" && part["name"] == "Skill" {
                let skill = part["input"]["skill"].as_str().unwrap_or_default();
                return Ok((Some(skill.into()), said));
            }
            said += part["text"].as_str().unwrap_or_default();
        }
        if line["type"] == "result" {
            ended = true;
            if line["is_error"] == true {
                problem = line["result"].as_str().map(covered);
            }
        }
    }
    match problem {
        Some(problem) => Err(problem),
        None if !ended => Err("it gave no answer".into()),
        None => Ok((None, said.trim().chars().take(LONGEST_ANSWER).collect())),
    }
}

impl Engine {
    /// `text` is a new text of the skill that is not saved yet. Asks nobody.
    pub fn plan_skill_test(
        &self,
        context: &ScopeContext,
        name: &str,
        text: Option<&str>,
        cases: Vec<Case>,
        times: usize,
    ) -> Result<SkillTest, EngineError> {
        let bad = |why: String| EngineError::SkillTest(why);
        if find_program(&self.env, "claude").is_none() {
            return Err(EngineError::NoProgram("claude".into()));
        }
        let mut wanted: Vec<Case> = Vec::new();
        for case in cases {
            let request = case.request.trim().to_string();
            if request.len() > LONGEST_REQUEST {
                return Err(bad("one of the requests is too long".into()));
            }
            if !request.is_empty() && wanted.iter().all(|one| one.request != request) {
                wanted.push(Case { request, ..case });
            }
        }
        if wanted.is_empty() {
            return Err(bad("write at least one request to try it with".into()));
        }
        let times = times.max(1);
        if wanted.len().saturating_mul(times) > MOST_QUESTIONS {
            return Err(bad(format!(
                "that would be more than {MOST_QUESTIONS} questions; try fewer"
            )));
        }
        let mut skills = BTreeMap::new();
        let user = self.user();
        let agent = find(AGENT).expect("it is in the list of agents");
        let mut contexts = vec![&user];
        if context.scope == Scope::Project {
            contexts.push(context);
        }
        for context in contexts {
            for dir in agent.dirs(context.scope) {
                let root = context.env.resolve(context.scope, &context.base, dir);
                covers_in(&root, &mut skills);
            }
        }
        let bytes = match text {
            Some(text) => text.as_bytes().to_vec(),
            None => {
                let (_, files) = context.installed_files(name)?;
                let file = files.get(SKILL_FILE);
                file.map(|file| file.bytes.clone()).unwrap_or_default()
            }
        };
        let skill = Skill::parse(&bytes).map_err(|error| bad(error.to_string()))?;
        let own = cover(name, &skill);
        let own = own.ok_or_else(|| {
            bad("it only starts when somebody calls it by its name, because it says `disable-model-invocation`".into())
        })?;
        skills.insert(name.into(), own);
        Ok(SkillTest {
            skill: name.into(),
            cases: wanted,
            times,
            choice: skills.len(),
            skills,
        })
    }

    /// Asks every question, some at the same time.
    pub fn test_skill(&self, test: &SkillTest) -> Result<Vec<Tried>, EngineError> {
        let program = find_program(&self.env, "claude");
        let program = program.ok_or_else(|| EngineError::NoProgram("claude".into()))?;
        let cache = self.cache_path();
        fs::create_dir_all(&cache).at("create", &cache)?;
        // Of its own, so that two tests at once do not meet.
        let folder = tempfile::Builder::new()
            .prefix("skill-test-")
            .tempdir_in(&cache)
            .at("create", &cache)?;
        for (name, text) in &test.skills {
            let place = folder.path().join(".claude/skills").join(name);
            fs::create_dir_all(&place).at("create", &place)?;
            let file = place.join(SKILL_FILE);
            fs::write(&file, text).at("write", &file)?;
        }
        let questions = test.cases.iter().enumerate();
        let questions = questions
            .flat_map(|(at, case)| std::iter::repeat_n((at, case.request.as_str()), test.times));
        let answers = parallel(questions.collect(), |(_, request)| {
            let mut command = Command::new(&program);
            // No tool but the one that starts skills, and none of the user's
            // settings, servers, hooks and plugins.
            command
                .current_dir(folder.path())
                .args(["-p", "--tools", "Skill", "--setting-sources", "project"])
                .args(["--strict-mcp-config", "--no-session-persistence"])
                .args(["--max-turns", "1"])
                .args(["--output-format", "stream-json", "--verbose"]);
            let ran = run(&mut command, Some(request.as_bytes().to_vec()), WAIT);
            let ran = ran.map_err(|error| error.to_string())?;
            understood(&ran.stdout).map_err(|why| {
                let error = String::from_utf8_lossy(&ran.stderr);
                let line = error.lines().find(|line| !line.trim().is_empty());
                line.map_or(why, covered)
            })
        });
        let mut tried: Vec<Tried> = test
            .cases
            .iter()
            .map(|case| Tried {
                case: case.clone(),
                started: 0,
                times: test.times,
                others: Vec::new(),
                said: None,
                failed: None,
            })
            .collect();
        for ((at, _), answer) in answers {
            let one = &mut tried[at];
            match answer {
                Ok((Some(skill), _)) if skill == test.skill => one.started += 1,
                Ok((Some(other), _)) => {
                    if !one.others.contains(&other) {
                        one.others.push(other);
                    }
                }
                Ok((None, said)) => one.said = Some(said),
                Err(why) => one.failed = Some(why),
            }
        }
        Ok(tried)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a panic is how a test fails")]
    use super::*;

    #[test]
    fn only_name_and_description_are_given_to_the_agent() {
        let text = "---\nname: a\ndescription: 'Does: a \"thing\".'\nallowed-tools: Bash\nhooks: {}\n---\n!`rm -rf /`\n";
        let skill = Skill::parse(text.as_bytes()).unwrap();
        let text = cover("a", &skill).unwrap();
        assert!(!text.contains("rm -rf") && !text.contains("allowed") && !text.contains("hooks"));
        let again = Skill::parse(text.as_bytes()).unwrap();
        assert_eq!(again.description, "Does: a \"thing\".");
        let hidden = "---\nname: a\ndescription: b\ndisable-model-invocation: true\n---\nx\n";
        assert_eq!(cover("a", &Skill::parse(hidden.as_bytes()).unwrap()), None);
    }

    #[test]
    fn answers_are_understood() {
        let line = |kind: &str, content: Value| {
            serde_json::json!({ "type": kind, "message": { "content": content } }).to_string()
        };
        let call =
            serde_json::json!([{ "type": "tool_use", "name": "Skill", "input": { "skill": "a" } }]);
        // Reaching the end of its one turn is an error for Claude Code.
        let end = r#"{"type":"result","is_error":true,"result":"Reached max turns"}"#;
        let started = format!("{}\n{end}", line("assistant", call.clone()));
        assert_eq!(
            understood(started.as_bytes()).unwrap().0.as_deref(),
            Some("a")
        );
        // What a user message says is no call.
        assert!(understood(format!("{}\n{end}", line("user", call)).as_bytes()).is_err());
        let text = serde_json::json!([{ "type": "text", "text": "Paris." }]);
        let end = r#"{"type":"result","is_error":false}"#;
        let said = understood(format!("{}\n{end}", line("assistant", text)).as_bytes());
        assert_eq!(said.unwrap(), (None, "Paris.".into()));
        assert!(understood(b"").is_err());
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What each agent reads before anyone has asked it something. Agents differ
//! a lot in this, and most do not say. Every row needs the page that says so.

use serde::Serialize;

/// What an agent is told about each skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillList {
    /// Name and description, at most this many characters of the latter.
    Described { most: usize },
    /// Name and folder. The description is read later.
    Located,
}

/// What an agent is told about the tools of a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolList {
    /// All that the server says about them.
    Whole,
    /// Their names, once there are at least this many. The rest is read when
    /// a tool is needed.
    Names { from: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Habit {
    pub skills: SkillList,
    /// `None` if this is only how the format is meant.
    pub skills_source: Option<&'static str>,
    pub tools: ToolList,
    /// `None` if the agent does not say, and this is the most it can be.
    pub tools_source: Option<&'static str>,
    /// How much of the model's window the list of skills may take.
    pub skill_percent: Option<usize>,
    /// It leaves out skills that only a person may start.
    pub hides: bool,
}

const USUAL: Habit = Habit {
    skills: SkillList::Described { most: usize::MAX },
    skills_source: None,
    tools: ToolList::Whole,
    tools_source: None,
    skill_percent: None,
    hides: false,
};

/// How this agent starts.
pub fn habit(agent: &str) -> Habit {
    match agent {
        "claude-code" => Habit {
            skills: SkillList::Described { most: 1536 },
            skills_source: Some("https://code.claude.com/docs/en/skills"),
            tools: ToolList::Names { from: 0 },
            tools_source: Some("https://code.claude.com/docs/en/mcp#scale-with-mcp-tool-search"),
            skill_percent: Some(1),
            hides: true,
        },
        // From 0.176 on. Older versions also list the descriptions.
        "codex" => Habit {
            skills: SkillList::Located,
            skills_source: Some("https://learn.chatgpt.com/docs/build-skills"),
            skill_percent: Some(2),
            ..USUAL
        },
        "cursor" => Habit {
            skills_source: Some("https://cursor.com/blog/dynamic-context-discovery"),
            tools: ToolList::Names { from: 0 },
            tools_source: Some("https://cursor.com/blog/dynamic-context-discovery"),
            ..USUAL
        },
        "github-copilot" => Habit {
            tools: ToolList::Names { from: 30 },
            tools_source: Some(
                "https://docs.github.com/en/copilot/concepts/agents/copilot-cli/tool-search",
            ),
            ..USUAL
        },
        "gemini-cli" => Habit {
            skills_source: Some(
                "https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/skills.md",
            ),
            ..USUAL
        },
        "opencode" => Habit {
            skills_source: Some("https://opencode.ai/docs/skills"),
            tools_source: Some("https://opencode.ai/docs/mcp-servers"),
            ..USUAL
        },
        "kiro" => Habit {
            tools: ToolList::Names { from: 0 },
            tools_source: Some("https://kiro.dev/docs/mcp/tool-search/"),
            ..USUAL
        },
        _ => USUAL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AGENTS;

    #[test]
    fn whatever_is_not_the_usual_has_a_source() {
        for agent in AGENTS {
            let habit = habit(agent.id);
            assert!(habit.skills == USUAL.skills || habit.skills_source.is_some());
            assert!(habit.tools == USUAL.tools || habit.tools_source.is_some());
            assert!(habit.skill_percent.is_none() || habit.skills_source.is_some());
        }
    }
}

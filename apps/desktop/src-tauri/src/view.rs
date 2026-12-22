//! What the window shows. These types are the whole interface between the two
//! sides; `src/bindings.ts` is generated from them.

use prowess_audit::Finding;
use prowess_engine::{Check, HistoryRecord, Hit, Plan, PlanItem, SourceRow};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The state of an installed skill, worst first when folders differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Condition {
    Fine,
    Edited,
    Missing,
    Disabled,
    /// Put there by something else.
    Unmanaged,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SkillRow {
    pub name: String,
    pub source: Option<String>,
    pub version: Option<String>,
    pub condition: Condition,
    /// Agents that read it, by id.
    pub visible_to: Vec<String>,
    pub needed_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentRow {
    pub id: String,
    pub name: String,
    pub found: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    /// The open project, or nothing for the user's own skills.
    pub project: Option<String>,
    pub agents: Vec<AgentRow>,
    pub skills: Vec<SkillRow>,
    pub history: Vec<Change>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    #[ts(type = "number")]
    pub id: u64,
    pub command: String,
    #[ts(type = "number")]
    pub time: u64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    pub level: String,
    pub message: String,
    pub fix: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub name: String,
    pub description: String,
    pub source: String,
    /// What to pick within the source.
    pub path: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub source: String,
    #[ts(type = "number")]
    pub skills: u64,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Request {
    Install {
        source: String,
        skills: Vec<String>,
        agents: Vec<String>,
    },
    Update {
        names: Vec<String>,
    },
    Remove {
        names: Vec<String>,
    },
    Enable {
        names: Vec<String>,
    },
    Disable {
        names: Vec<String>,
    },
    Undo,
}

/// A plan waiting for approval. Only its number goes back to be applied.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    pub id: u32,
    pub items: Vec<ItemView>,
    /// Skills left alone, and why.
    pub skipped: Vec<String>,
    /// Rules that forbid it. Nothing can be done about these here.
    pub refused: Vec<String>,
    /// Skills with critical findings, which need a second confirmation.
    pub critical: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ItemView {
    pub name: String,
    pub action: String,
    pub source: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub agents: Vec<String>,
    pub folders: Vec<String>,
    pub needed_by: Vec<String>,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    pub findings: Vec<FindingView>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FindingView {
    pub severity: String,
    pub title: String,
    pub place: String,
    pub evidence: String,
    pub advice: String,
}

/// A serde name such as `take-away`, as plain text.
fn word(value: &impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(text)) => text,
        _ => String::new(),
    }
}

fn version(entry: Option<&prowess_engine::LockEntry>) -> Option<String> {
    let entry = entry?;
    let short = |commit: &String| commit.chars().take(7).collect();
    entry
        .version
        .clone()
        .or_else(|| entry.revision.as_ref().map(short))
}

impl SkillRow {
    pub fn version_of(entry: &prowess_engine::LockEntry) -> Option<String> {
        version(Some(entry))
    }
}

impl From<&Finding> for FindingView {
    fn from(finding: &Finding) -> Self {
        let line = finding.line.map(|line| format!(":{line}"));
        Self {
            severity: finding.severity.label().into(),
            title: finding.title.into(),
            place: format!("{}{}", finding.file, line.unwrap_or_default()),
            evidence: finding.evidence.clone(),
            advice: finding.advice.into(),
        }
    }
}

impl PlanView {
    pub fn new(id: u32, plan: &Plan) -> Self {
        let changing = plan
            .items
            .iter()
            .filter(|item| item.action != prowess_engine::Action::Unchanged);
        Self {
            id,
            items: changing.map(|item| item_view(item, plan)).collect(),
            skipped: plan.skipped.iter().map(ToString::to_string).collect(),
            refused: plan.refused().iter().map(ToString::to_string).collect(),
            critical: plan.critical(),
        }
    }
}

fn item_view(item: &PlanItem, plan: &Plan) -> ItemView {
    let entry = item.after.as_ref().or(item.before.as_ref());
    // In an update, what was accepted before is not news.
    let shown = match item.action {
        prowess_engine::Action::Update => &item.findings[..item.new_findings],
        _ => &item.findings[..],
    };
    let dependency = item.after.as_ref().is_some_and(|entry| entry.dependency);
    ItemView {
        name: item.name.clone(),
        action: word(&item.action),
        source: entry.map(|entry| entry.source.clone()),
        from: version(item.before.as_ref()),
        to: version(item.after.as_ref()),
        agents: entry.map(|entry| entry.agents.clone()).unwrap_or_default(),
        folders: item
            .targets
            .iter()
            .map(|target| target.dir.clone())
            .collect(),
        needed_by: if dependency {
            plan.needed_by(&item.name)
        } else {
            Vec::new()
        },
        added: item.files.added.clone(),
        changed: item.files.changed.clone(),
        removed: item.files.removed.clone(),
        findings: shown.iter().map(FindingView::from).collect(),
    }
}

impl From<&Check> for Health {
    fn from(check: &Check) -> Self {
        Self {
            level: word(&check.level),
            message: check.message.clone(),
            fix: check.fix.clone(),
        }
    }
}

impl From<Hit> for Offer {
    fn from(hit: Hit) -> Self {
        Self {
            name: hit.name,
            description: hit.description,
            source: hit.source,
            path: hit.path,
        }
    }
}

impl From<SourceRow> for Source {
    fn from(row: SourceRow) -> Self {
        Self {
            source: row.source,
            skills: row.skills,
        }
    }
}

impl From<&HistoryRecord> for Change {
    fn from(record: &HistoryRecord) -> Self {
        Self {
            id: record.id,
            command: record.command.clone(),
            time: record.time,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fails when the file is out of date. `UPDATE_BINDINGS=1` rewrites it.
    #[test]
    fn bindings_are_current() {
        let config = ts_rs::Config::default();
        let types = [
            Condition::decl(&config),
            SkillRow::decl(&config),
            AgentRow::decl(&config),
            Overview::decl(&config),
            Change::decl(&config),
            Health::decl(&config),
            Offer::decl(&config),
            Source::decl(&config),
            Request::decl(&config),
            PlanView::decl(&config),
            ItemView::decl(&config),
            FindingView::decl(&config),
        ];
        let mut text = String::from("// Generated from src-tauri/src/view.rs. Do not edit.\n");
        for one in types {
            text += &format!("\nexport {one}\n");
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/bindings.ts");
        if std::env::var_os("UPDATE_BINDINGS").is_some() {
            std::fs::write(path, &text).unwrap();
        }
        let current = std::fs::read_to_string(path).unwrap_or_default();
        assert_eq!(current.replace("\r\n", "\n"), text);
    }
}

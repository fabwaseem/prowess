// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What the window shows. These types are the whole interface between the two
//! sides; `src/bindings.ts` is generated from them.

use crate::desk::display;
use crate::look::visible;
use crate::servers::ServerPlanView;
use prowess_audit::Finding;
use prowess_engine::{
    Check, HistoryRecord, Hit, Plan, PlanItem, SourceRow, Suggestion, UpdateCheck, UpdateState,
    WishKind,
};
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
    /// Another tool has put one with this name somewhere else.
    pub doubled: bool,
    pub needed_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentRow {
    pub id: String,
    pub name: String,
    pub found: bool,
    /// Tried with the real program, not only read about.
    pub tested: bool,
    /// The user has described it.
    pub own: bool,
    pub program: Option<String>,
    pub settings: Option<String>,
    /// Where it looks for skills here, its own folder first.
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    /// The open project, or nothing for the user's own skills.
    pub project: Option<String>,
    pub agents: Vec<AgentRow>,
    /// Who gets a skill when nobody is named, by id.
    pub default_agents: Vec<String>,
    pub skills: Vec<SkillRow>,
    pub history: Vec<Change>,
    /// From agents, for every project.
    pub suggestions: Vec<Wish>,
}

/// Prowess itself.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    /// Whether this copy can be updated from within.
    pub updates: bool,
    /// How to start the command line: its name, or where it is.
    pub command: Option<String>,
}

/// A version of Prowess that is downloaded and ready to be installed.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewVersion {
    pub version: String,
    /// Markdown.
    pub notes: String,
}

/// A skill, server or plugin that an agent asks for.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Wish {
    pub id: String,
    /// `skill`, `server` or `plugin`.
    pub kind: String,
    /// For a plugin, the agent it is for.
    pub agent: Option<String>,
    pub name: String,
    pub source: String,
    /// In the agent's own words.
    pub reason: String,
    /// Nothing for the whole user account.
    pub project: Option<String>,
}

/// Everything about one skill.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub description: Option<String>,
    pub license: Option<String>,
    pub requires: Option<String>,
    pub allowed_tools: Option<String>,
    /// The branch, tag or range it follows.
    pub follows: Option<String>,
    pub commit: Option<String>,
    pub folder: Option<String>,
    pub files: Vec<FileRow>,
    pub findings: Vec<FindingView>,
    /// How carefully it is made. Says nothing about danger.
    pub quality: Vec<Trait>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Trait {
    pub good: bool,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Scanned {
    pub name: String,
    pub description: Option<String>,
    pub files: u32,
    #[ts(type = "number")]
    pub bytes: u64,
    pub findings: Vec<FindingView>,
    /// Why it could not be read.
    pub problem: Option<String>,
}

/// `kind` is `same`, `added`, `removed`, or `gap` for lines left out.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    pub kind: String,
    pub line: Option<u32>,
    pub text: String,
}

impl DiffLine {
    pub fn gap() -> Self {
        Self {
            kind: "gap".into(),
            line: None,
            text: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub file: String,
    pub exists: bool,
    pub policy: bool,
    pub wanted: Vec<WantedRow>,
    /// Installed, but not in the file.
    pub unlisted: Vec<String>,
    pub servers: Vec<WantedServer>,
    /// Shared with the project, but not in the file.
    pub unlisted_servers: Vec<String>,
    pub plugins: Vec<WantedPlugin>,
    /// Files of other tools here that ask for skills or servers.
    pub others: Vec<String>,
}

/// What fits one thing that a project is built with.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Recommended {
    pub technology: String,
    /// The file that shows it.
    pub evidence: String,
    pub things: Vec<RecommendedThing>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecommendedThing {
    /// `skill`, `server` or `plugin`.
    pub kind: String,
    pub name: String,
    /// Finds it in Discover.
    pub search: String,
    pub about: String,
}

/// A plugin that the file lists, for an agent that is on this computer.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WantedPlugin {
    pub agent: String,
    pub id: String,
    pub is_here: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WantedServer {
    pub name: String,
    /// The command or address, without keys.
    pub what: String,
    /// `fine`, `missing` or `changed`.
    pub state: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WantedRow {
    pub name: String,
    pub source: String,
    pub follows: Option<String>,
    /// Installed just as the file says.
    pub in_step: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FileRow {
    pub path: String,
    #[ts(type = "number")]
    pub bytes: u64,
}

/// What a look at the source said about one skill.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub name: String,
    /// Whether updating would bring it.
    pub ready: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    pub active: bool,
    /// Installed skills and servers that break them.
    pub broken: Vec<String>,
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
    /// A link that leads nowhere and can be deleted.
    pub dead_link: Option<String>,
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
    /// Take over skills that something else installed.
    Adopt {
        names: Vec<String>,
    },
    /// Give installed skills to more agents.
    Extend {
        names: Vec<String>,
        agents: Vec<String>,
    },
    /// Give one agent the skills and servers that another one has.
    Migrate {
        from: String,
        to: String,
    },
    /// Install what the project file lists.
    Sync {
        prune: bool,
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

/// Something that can go together with what is removed.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Companion {
    pub name: String,
    pub why: String,
    /// What to suggest.
    pub chosen: bool,
    /// Agents that have it.
    pub agents: Vec<String>,
}

/// What to show of all the skills there are.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub words: String,
    pub group: Option<String>,
    pub order: Order,
    /// Only from the makers of the products.
    pub official: bool,
    /// None with serious danger signs.
    pub calm: bool,
    /// Names to leave out.
    pub without: Vec<String>,
    /// How many of them are shown already.
    pub from: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Order {
    #[default]
    Installs,
    Trending,
    Fewest,
    Name,
    Source,
}

/// Some of the skills that fit a query.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Shelf {
    /// The day the list was made.
    pub made: String,
    /// How many skills are on the list.
    pub all: usize,
    /// How many of them fit.
    pub fitting: usize,
    /// How many would fit in each group, and in all groups together.
    pub groups: Vec<(String, usize)>,
    pub in_all_groups: usize,
    /// False until `whole_list` has fetched the newest list.
    pub whole: bool,
    /// It is known how much some have grown.
    pub trending: bool,
    /// The next of those that fit.
    pub skills: Vec<ShelfSkill>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShelfSkill {
    pub name: String,
    pub description: String,
    pub source: String,
    pub path: String,
    /// Unknown for those from the user's own sources.
    #[ts(type = "number | null")]
    pub installs: Option<u64>,
    /// Those of the last week counted, if it has grown and that is known.
    #[ts(type = "number | null")]
    pub week: Option<u64>,
    pub official: bool,
    /// The worst danger sign when the list was made.
    pub danger: Option<String>,
}

/// A skill and a server that go together.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Relation {
    pub skill: String,
    pub server: String,
    /// `inside`, `same-name` or `calls`.
    pub why: String,
    /// No agent has the server.
    pub missing: bool,
}

/// What became of skills that other tools installed.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Adopted {
    pub taken: Vec<String>,
    /// Those that stay as they are, and why.
    pub left: Vec<(String, String)>,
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
    /// Servers that belong to skills that are removed, or that come back when
    /// that is undone.
    pub related: Vec<Companion>,
    /// Servers that the project file asks for.
    pub servers: Vec<ServerPlanView>,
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

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FindingView {
    /// To mark it as safe. `None` where that is not possible.
    pub id: Option<String>,
    /// The user has marked it as safe.
    pub accepted: bool,
    pub severity: String,
    pub title: String,
    pub place: String,
    pub evidence: String,
    pub advice: String,
}

impl From<prowess_core::Trait> for Trait {
    fn from(one: prowess_core::Trait) -> Self {
        Self {
            good: one.good,
            text: one.text.into(),
        }
    }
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
            id: None,
            accepted: false,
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
            related: Vec::new(),
            critical: plan.critical(),
            servers: Vec::new(),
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

impl Update {
    /// `None` if there is nothing to tell.
    pub fn new(check: &UpdateCheck) -> Option<Self> {
        let short = |commit: &String| commit.chars().take(7).collect::<String>();
        let (ready, message) = match &check.state {
            UpdateState::Current | UpdateState::Pinned { newer: None } => return None,
            UpdateState::Available { revision, version } => {
                let new = version.clone().or_else(|| revision.as_ref().map(short));
                (
                    true,
                    new.map_or("Update ready".into(), |v| format!("{v} is ready")),
                )
            }
            UpdateState::Pinned { newer: Some(new) } => (
                false,
                format!("{new} is out, but this one is fixed to its version"),
            ),
            UpdateState::TagMoved { tag, .. } => (
                false,
                format!("{tag} now points to other content, which should not happen"),
            ),
            UpdateState::GoneUpstream => (false, "No longer at its source".into()),
            UpdateState::Failed { error } => (false, format!("Could not check: {error}")),
        };
        Some(Self {
            name: check.name.clone(),
            ready,
            message,
        })
    }
}

impl From<&Check> for Health {
    fn from(check: &Check) -> Self {
        Self {
            level: word(&check.level),
            message: check.message.clone(),
            // The button says it, and commands mean nothing in a window.
            fix: check.fix.clone().filter(|_| check.dead_link.is_none()),
            dead_link: check
                .dead_link
                .as_deref()
                .map(|p| p.to_string_lossy().into()),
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

impl From<Suggestion> for Offer {
    fn from(suggestion: Suggestion) -> Self {
        Self {
            path: suggestion.place().into(),
            name: suggestion.name,
            description: suggestion.description,
            source: suggestion.source,
        }
    }
}

impl From<Suggestion> for Wish {
    fn from(suggestion: Suggestion) -> Self {
        let kind = match suggestion.kind {
            WishKind::Skill => "skill",
            WishKind::Server => "server",
            WishKind::Plugin => "plugin",
        };
        Self {
            id: suggestion.id,
            kind: kind.into(),
            agent: suggestion.agent,
            name: visible(&suggestion.name),
            source: suggestion.source,
            reason: visible(&suggestion.reason),
            project: suggestion.project.as_deref().map(display),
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
    use crate::instructions::{
        GuideChange, GuideFile, GuidePlan, GuideShare, GuideText, GuidedAgent, Guides,
    };
    use crate::labels::{FoundLineView, FoundView, LabelView};
    use crate::link::Linked;
    use crate::plugins::{
        PluginCard, PluginOrder, PluginParts, PluginPlanView, PluginQuery, PluginRequest,
        PluginRow, PluginShelf, PluginSigns, PluginSource, Plugins,
    };
    use crate::server_shelf::{ServerCard, ServerOrder, ServerQuery, ServerShelf};
    use crate::servers::{
        Neglected, ServerAgent, ServerDraft, ServerField, ServerHolder, ServerOffer,
        ServerPlanView, ServerRequest, ServerRow, ServerStepView, ServerWay, Servers, UpkeepView,
    };
    use crate::sets::{MemberView, SetPlanView, SetSwitch, SetView, Sets};
    use crate::setup::{SetupPlanView, SetupSaved, SetupServer};

    use crate::cost::{CostView, PartView};
    use crate::hooks::{HookView, Hooks};
    use crate::kept::{KeptView, TraceView};
    use crate::opinion::{ModelView, OpinionView, QuestionView, TopicKind, VerdictView};
    use crate::trial::{ServedSkillView, ToolChangeView, ToolView, TrialPlanView, TrialView};
    use crate::writing::{CaseView, CheckedTextView, OwnTextView, TestPlanView, TriedView};

    /// Fails when the file is out of date. `UPDATE_BINDINGS=1` rewrites it.
    #[test]
    fn bindings_are_current() {
        let config = ts_rs::Config::default();
        let types = [
            Condition::decl(&config),
            SkillRow::decl(&config),
            AgentRow::decl(&config),
            Overview::decl(&config),
            Details::decl(&config),
            FileRow::decl(&config),
            Scanned::decl(&config),
            DiffLine::decl(&config),
            ProjectView::decl(&config),
            WantedRow::decl(&config),
            WantedServer::decl(&config),
            WantedPlugin::decl(&config),
            LabelView::decl(&config),
            FoundLineView::decl(&config),
            FoundView::decl(&config),
            Linked::decl(&config),
            SetupSaved::decl(&config),
            SetupServer::decl(&config),
            SetupPlanView::decl(&config),
            GuideFile::decl(&config),
            GuidedAgent::decl(&config),
            GuideChange::decl(&config),
            Guides::decl(&config),
            GuideText::decl(&config),
            GuideShare::decl(&config),
            GuidePlan::decl(&config),
            Update::decl(&config),
            Rules::decl(&config),
            Change::decl(&config),
            Health::decl(&config),
            AppInfo::decl(&config),
            NewVersion::decl(&config),
            Wish::decl(&config),
            Offer::decl(&config),
            Source::decl(&config),
            Request::decl(&config),
            PlanView::decl(&config),
            Companion::decl(&config),
            Query::decl(&config),
            Order::decl(&config),
            Shelf::decl(&config),
            ShelfSkill::decl(&config),
            Relation::decl(&config),
            Adopted::decl(&config),
            ItemView::decl(&config),
            FindingView::decl(&config),
            ServerRow::decl(&config),
            ServerHolder::decl(&config),
            ServerAgent::decl(&config),
            Servers::decl(&config),
            Neglected::decl(&config),
            UpkeepView::decl(&config),
            ServerOffer::decl(&config),
            ServerWay::decl(&config),
            ServerField::decl(&config),
            ServerQuery::decl(&config),
            ServerOrder::decl(&config),
            ServerShelf::decl(&config),
            ServerCard::decl(&config),
            ServerDraft::decl(&config),
            ServerRequest::decl(&config),
            ServerPlanView::decl(&config),
            ServerStepView::decl(&config),
            CostView::decl(&config),
            PartView::decl(&config),
            HookView::decl(&config),
            Hooks::decl(&config),
            TopicKind::decl(&config),
            ModelView::decl(&config),
            QuestionView::decl(&config),
            VerdictView::decl(&config),
            OpinionView::decl(&config),
            OwnTextView::decl(&config),
            CheckedTextView::decl(&config),
            CaseView::decl(&config),
            TestPlanView::decl(&config),
            TriedView::decl(&config),
            crate::own::PluginRecipe::decl(&config),
            crate::own::MadePlugin::decl(&config),
            Trait::decl(&config),
            Recommended::decl(&config),
            RecommendedThing::decl(&config),
            KeptView::decl(&config),
            crate::servers::SafeKeys::decl(&config),
            TraceView::decl(&config),
            TrialPlanView::decl(&config),
            TrialView::decl(&config),
            ToolChangeView::decl(&config),
            ToolView::decl(&config),
            ServedSkillView::decl(&config),
            PluginRow::decl(&config),
            PluginParts::decl(&config),
            Plugins::decl(&config),
            PluginSigns::decl(&config),
            PluginQuery::decl(&config),
            PluginOrder::decl(&config),
            PluginShelf::decl(&config),
            PluginSource::decl(&config),
            PluginCard::decl(&config),
            PluginRequest::decl(&config),
            PluginPlanView::decl(&config),
            MemberView::decl(&config),
            SetView::decl(&config),
            Sets::decl(&config),
            SetSwitch::decl(&config),
            SetPlanView::decl(&config),
        ];
        let mut text = String::from(
            "// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>\n\
             // SPDX-License-Identifier: AGPL-3.0-only\n\n\
             // Generated from src-tauri/src/view.rs. Do not edit.\n",
        );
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

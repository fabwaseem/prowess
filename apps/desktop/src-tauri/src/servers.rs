// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! MCP servers in the window: what the agents have, what the registry offers,
//! and changes. Keys never go to the page; it only learns that one is set.

use crate::accepted::server_findings;
use crate::desk::{Answer, Desk, display, known, say, take};
use crate::look::visible;
use crate::view::{Change, Companion, FindingView};
use prowess_agents::Agent;
use prowess_engine::{
    Accepted, Copies, KeysTo, ServerAction, ServerCopy, ServerPlan, ServerRecord, StepKind,
};
use prowess_servers::{Finding, Link, Offer, Status, Upkeep, understand};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use ts_rs::TS;

/// A server by name, and every agent that has it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerRow {
    pub name: String,
    /// Agents have different servers under this name.
    pub differs: bool,
    pub copies: Vec<ServerHolder>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerHolder {
    pub agent: String,
    /// The command or address, without keys.
    pub what: String,
    /// Runs on this computer, as opposed to elsewhere.
    pub local: bool,
    /// Prowess can copy it to other agents.
    pub understood: bool,
    /// Names of its variables or headers, and whether each is set.
    pub values: Vec<(String, String)>,
    pub enabled: bool,
    pub path: String,
    /// Only for the user, although it is in a project.
    pub private: bool,
    /// Names of keys that are in the file as plain text and can be moved.
    pub open_keys: Vec<String>,
    /// Names of keys that are in the system's safe.
    pub safe_keys: Vec<String>,
    pub findings: Vec<FindingView>,
    /// Why nobody looks after it any more, if that was found.
    pub neglected: Option<Neglected>,
}

/// Keys that Prowess has put into the system's safe, by name.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SafeKeys {
    pub place: String,
    pub server: String,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Neglected {
    pub problem: String,
    pub advice: String,
    /// It may do harm, and not only gets no more fixes.
    pub dangerous: bool,
    /// The words of its publisher, or of who has reported it.
    pub note: Option<String>,
}

/// What asking about the packages of the servers has found.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UpkeepView {
    pub checked: usize,
    pub neglected: usize,
    /// Those of them that may do harm.
    pub dangerous: Vec<String>,
    /// Those that could not be checked, and why.
    pub failed: Vec<String>,
    /// Those that are no packages.
    pub others: usize,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerAgent {
    pub id: String,
    /// Its servers can be turned off without removing them.
    pub can_switch: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Servers {
    pub servers: Vec<ServerRow>,
    /// Those that can have servers here.
    pub agents: Vec<ServerAgent>,
    /// Files that could not be read, and why.
    pub unreadable: Vec<String>,
    /// What undoing would undo.
    pub last: Option<String>,
    /// The changes that can be undone, the newest first.
    pub history: Vec<Change>,
}

/// From the MCP registry.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerOffer {
    pub name: String,
    pub short_name: String,
    pub description: String,
    pub version: String,
    pub deprecated: bool,
    /// Its home page or source.
    pub address: Option<String>,
    pub ways: Vec<ServerWay>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerWay {
    pub what: String,
    pub local: bool,
    pub fields: Vec<ServerField>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerField {
    pub key: String,
    pub description: String,
    pub required: bool,
    pub secret: bool,
    pub default: Option<String>,
    pub example: Option<String>,
    pub choices: Vec<String>,
    /// The environment variable that is used if a key is left empty.
    pub variable: String,
}

/// A server found in pasted text.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerDraft {
    pub name: String,
    pub what: String,
    pub values: Vec<(String, String)>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum ServerRequest {
    /// The one that was looked at last.
    Offer {
        offer: String,
        way: usize,
        answers: BTreeMap<String, String>,
        name: String,
        agents: Vec<String>,
    },
    Pasted {
        text: String,
        index: usize,
        name: String,
        agents: Vec<String>,
    },
    /// Give what one agent has to others.
    Share {
        name: String,
        from: String,
        agents: Vec<String>,
    },
    Remove {
        name: String,
        agents: Vec<String>,
    },
    Enable {
        name: String,
        agents: Vec<String>,
    },
    Disable {
        name: String,
        agents: Vec<String>,
    },
}

impl ServerRequest {
    fn name(&self) -> &str {
        match self {
            Self::Offer { name, .. }
            | Self::Pasted { name, .. }
            | Self::Share { name, .. }
            | Self::Remove { name, .. }
            | Self::Enable { name, .. }
            | Self::Disable { name, .. } => name,
        }
    }
}

/// A change waiting for approval.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerPlanView {
    pub id: u32,
    pub name: String,
    /// What the agents will run or connect to.
    pub what: Option<String>,
    pub local: bool,
    pub values: Vec<(String, String)>,
    pub steps: Vec<ServerStepView>,
    pub skipped: Vec<String>,
    pub notes: Vec<String>,
    /// Environment variables that it needs and that are not set.
    pub unset: Vec<String>,
    pub findings: Vec<FindingView>,
    /// Rules that forbid it.
    pub refused: Vec<String>,
    /// Needs a second confirmation.
    pub critical: bool,
    /// Skills that belong to it, when it is removed everywhere.
    pub related: Vec<Companion>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerStepView {
    /// `add`, `replace`, `remove`, `enable` or `disable`.
    pub kind: String,
    pub agents: Vec<String>,
    pub path: String,
}

fn verb(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Add => "add",
        StepKind::Replace => "replace",
        StepKind::Remove => "remove",
        StepKind::Enable => "enable",
        StepKind::Disable => "disable",
    }
}

impl From<&ServerRecord> for Change {
    fn from(record: &ServerRecord) -> Self {
        Self {
            id: record.id,
            command: format!("{} {}", verb(record.kind), record.name),
            time: record.time,
        }
    }
}

pub(crate) fn values(link: &Link) -> Vec<(String, String)> {
    let kept = link.guarded().map_or_else(Vec::new, |keys| keys.names);
    let named = match link {
        Link::Local { env, .. } => env,
        Link::Http { headers, .. } | Link::Sse { headers, .. } => headers,
    };
    let shown = named
        .iter()
        .map(|(name, value)| (name.clone(), value.shown()));
    let kept = kept.into_iter();
    let kept = kept.map(|name| (name, "in the system's safe".into()));
    shown.chain(kept).collect()
}

pub(crate) fn is_local(link: &Link) -> bool {
    matches!(link, Link::Local { .. })
}

impl From<&Finding> for FindingView {
    fn from(finding: &Finding) -> Self {
        Self {
            id: None,
            accepted: false,
            severity: finding.severity.label().into(),
            title: finding.title.into(),
            place: String::new(),
            evidence: String::new(),
            advice: finding.advice.clone(),
        }
    }
}

impl ServerHolder {
    fn new(copy: &ServerCopy, accepted: &Accepted, upkeep: Option<Upkeep>) -> Self {
        let link = copy.entry.link.as_ref();
        Self {
            agent: copy.agent.into(),
            what: match link {
                Ok(link) => link.itself().shown(),
                Err(reason) => format!("Prowess does not understand it: {reason}"),
            },
            local: link.is_ok_and(is_local),
            understood: link.is_ok(),
            values: link.map(values).unwrap_or_default(),
            enabled: copy.entry.enabled,
            path: display(&copy.path),
            private: copy.private,
            open_keys: match link {
                Ok(link) if link.guarded().is_none() => link.open_keys(),
                _ => Vec::new(),
            },
            safe_keys: link
                .ok()
                .and_then(Link::guarded)
                .map_or_else(Vec::new, |keys| keys.names),
            findings: server_findings(copy, accepted),
            neglected: upkeep.and_then(|upkeep| {
                Some(Neglected {
                    problem: upkeep.problem()?.into(),
                    dangerous: upkeep.is_dangerous(),
                    advice: upkeep.advice().into(),
                    note: upkeep.note.map(|note| visible(&note)),
                })
            }),
        }
    }
}

impl From<&Offer> for ServerOffer {
    fn from(offer: &Offer) -> Self {
        let ways = offer.ways.iter().map(|way| ServerWay {
            what: way.what.clone(),
            local: way.kind != prowess_servers::WayKind::Remote,
            fields: way
                .fields
                .iter()
                .map(|field| ServerField {
                    key: field.key.clone(),
                    description: field.description.clone(),
                    required: field.required,
                    secret: field.secret,
                    // A key is not repeated, wherever it comes from.
                    default: field.default.clone().filter(|_| !field.secret),
                    example: field.example.clone(),
                    choices: field.choices.clone(),
                    variable: field.variable.clone(),
                })
                .collect(),
        });
        Self {
            name: offer.name.clone(),
            short_name: offer.short_name().into(),
            description: offer.description.clone(),
            version: offer.version.clone(),
            deprecated: offer.status != Status::Active,
            address: offer.repository.clone().or_else(|| offer.website.clone()),
            ways: ways.collect(),
        }
    }
}

impl ServerPlanView {
    pub fn new(id: u32, plan: &ServerPlan) -> Self {
        let named = |ids: &[&str]| ids.iter().map(ToString::to_string).collect();
        let step = |step: &prowess_engine::ServerStep| ServerStepView {
            kind: verb(step.kind).into(),
            agents: named(&step.agents),
            path: display(&step.path),
        };
        let skipped = plan.skipped.iter().map(|skipped| {
            let name = prowess_agents::find(skipped.agent).map_or(skipped.agent, |a| a.name);
            format!("{name}: {}", skipped.reason)
        });
        Self {
            id,
            name: plan.name.clone(),
            what: plan.link.as_ref().map(Link::shown),
            local: plan.link.as_ref().is_some_and(is_local),
            values: plan.link.as_ref().map(values).unwrap_or_default(),
            steps: plan.steps.iter().map(step).collect(),
            skipped: skipped.collect(),
            notes: plan.notes.clone(),
            unset: plan.unset.clone(),
            findings: plan.findings.iter().map(FindingView::from).collect(),
            refused: plan.refused().iter().map(ToString::to_string).collect(),
            critical: plan.is_critical(),
            related: Vec::new(),
        }
    }
}

impl Desk {
    /// Goes online, unlike `servers`.
    pub fn check_upkeep(&self) -> Answer<UpkeepView> {
        let report = self.engine.check_upkeep(&[self.context()?]).map_err(say)?;
        let bad = |one: &&prowess_engine::CheckedServer| one.upkeep.problem().is_some();
        let line = |(name, reason): &(String, String)| format!("{name}: {reason}");
        Ok(UpkeepView {
            checked: report.checked.len(),
            neglected: report.checked.iter().filter(bad).count(),
            dangerous: report
                .checked
                .iter()
                .filter(|one| one.upkeep.is_dangerous())
                .map(|one| visible(&one.name))
                .collect(),
            failed: report.failed.iter().map(line).collect(),
            others: report.others.len(),
        })
    }

    pub fn servers(&self) -> Answer<Servers> {
        let context = self.context()?;
        let list = self.engine.servers(&context);
        let accepted = self.accepted()?;
        let upkeep = self.engine.known_upkeep().map_err(say)?;
        let mut servers: Vec<ServerRow> = Vec::new();
        for group in list.servers.chunk_by(|a, b| a.entry.name == b.entry.name) {
            let first = &group[0].entry;
            servers.push(ServerRow {
                name: first.name.clone(),
                differs: group.iter().any(|copy| copy.entry.link != first.link),
                copies: group
                    .iter()
                    .map(|copy| {
                        let known = copy.entry.link.as_ref().ok().and_then(&upkeep);
                        ServerHolder::new(copy, &accepted, known)
                    })
                    .collect(),
            });
        }
        let agents = self.engine.server_agents(&context).into_iter();
        let last = self.engine.server_history(&context).map_err(say)?;
        let problem = |(path, reason): &(PathBuf, String)| format!("{}: {reason}", display(path));
        Ok(Servers {
            servers,
            agents: agents
                .map(|(id, can_switch)| ServerAgent {
                    id: id.into(),
                    can_switch,
                })
                .collect(),
            unreadable: list.unreadable.iter().map(problem).collect(),
            last: last
                .first()
                .map(|record| format!("{} {}", verb(record.kind), record.name)),
            history: last.iter().map(Change::from).collect(),
        })
    }

    pub fn plan_server(&self, request: ServerRequest) -> Answer<ServerPlanView> {
        self.state().pending_servers.clear();
        self.add_server_plan(request)
    }

    /// Many changes to approve together, and why others are not possible.
    pub fn plan_servers(&self, requests: Vec<ServerRequest>) -> (Vec<ServerPlanView>, Vec<String>) {
        self.state().pending_servers.clear();
        let mut plans = Vec::new();
        let mut failed = Vec::new();
        for request in requests {
            let name = request.name().to_string();
            match self.add_server_plan(request) {
                Ok(plan) => plans.push(plan),
                Err(error) => failed.push(format!("{name}: {error}")),
            }
        }
        (plans, failed)
    }

    fn add_server_plan(&self, request: ServerRequest) -> Answer<ServerPlanView> {
        let context = self.context()?;
        // Whatever is replaced is shown in the plan, and can be put back.
        let put = |link| ServerAction::Put {
            link,
            replace: true,
        };
        let (name, action, agents) = match request {
            ServerRequest::Offer {
                offer,
                way,
                mut answers,
                name,
                agents,
            } => {
                let state = self.state();
                let mut offers = state.offers.iter();
                let offer = offers.find(|known| known.name == offer);
                let way = offer.and_then(|offer| offer.ways.get(way));
                let way =
                    way.ok_or("this is no longer the server that was looked at; choose it again")?;
                way.keys_from_environment(&mut answers);
                (name, put(way.fill(&answers).map_err(say)?), agents)
            }
            ServerRequest::Pasted {
                text,
                index,
                name,
                agents,
            } => {
                let drafts = understand(&text).map_err(say)?;
                let draft = drafts.into_iter().nth(index);
                let draft = draft.ok_or("there is no such server in the text")?;
                (name, put(draft.link), agents)
            }
            ServerRequest::Share { name, from, agents } => {
                let list = self.engine.servers(&context).servers;
                let mut copies = list.into_iter();
                let copy = copies.find(|copy| copy.entry.name == name && copy.agent == from);
                let copy = copy.ok_or_else(|| format!("{from} no longer has {name}"))?;
                (name, put(copy.entry.link?), agents)
            }
            ServerRequest::Remove { name, agents } => (name, ServerAction::Remove, agents),
            ServerRequest::Enable { name, agents } => (name, ServerAction::Enable, agents),
            ServerRequest::Disable { name, agents } => (name, ServerAction::Disable, agents),
        };
        let agents: Vec<&'static Agent> = known(&agents)?;
        let plan = self.engine.plan_server(&context, &name, action, &agents);
        let plan = plan.map_err(say)?;
        let related = self.skills_with(&context, &plan)?;
        let mut state = self.state();
        state.last_id += 1;
        let mut view = ServerPlanView::new(state.last_id, &plan);
        view.related = related;
        let id = state.last_id;
        state.pending_servers.push((id, plan, context));
        Ok(view)
    }

    /// `also` are skills to remove as well.
    pub fn apply_server(&self, id: u32, allow_critical: bool, also: &[String]) -> Answer<()> {
        let (plan, context) = take(&mut self.state().pending_servers, id)?;
        let _changing = self.no_changes();
        if also.is_empty() {
            let done = self.engine.apply_server(&context, &plan, allow_critical);
            return done.map(drop).map_err(say);
        }
        let skills = self.engine.plan_remove(&context, also, Copies::All, false);
        let servers = [plan.name.clone()];
        self.engine
            .remove_together(&context, Some(skills.map_err(say)?), &servers)
            .map(drop)
            .map_err(say)
    }

    /// Moves the keys of a server into the system's safe, or back into the
    /// files of all its agents.
    pub fn move_keys(&self, name: &str, back: bool) -> Answer<()> {
        let context = self.context()?;
        let to = if back { KeysTo::File } else { KeysTo::Safe };
        let agents = prowess_agents::agents();
        let _changing = self.no_changes();
        let plan = self.engine.plan_keys(&context, name, to, &agents);
        self.engine
            .apply_keys(&context, &plan.map_err(say)?)
            .map_err(say)
    }

    pub fn safe_keys(&self) -> Answer<Vec<SafeKeys>> {
        let kept = self.engine.kept_keys().map_err(say)?.into_iter();
        let view = |keys: prowess_engine::KeptKeys| SafeKeys {
            server: visible(&keys.server),
            names: keys.names,
            place: keys.place,
        };
        Ok(kept.map(view).collect())
    }

    pub fn forget_keys(&self, place: &str) -> Answer<()> {
        self.engine.forget_keys(place).map(drop).map_err(say)
    }

    /// Undoes the last change to servers. Returns what it was.
    pub fn undo_server(&self) -> Answer<String> {
        let context = self.context()?;
        let _changing = self.no_changes();
        let record = self.engine.undo_server(&context, None).map_err(say)?;
        let done = format!("{} {}", verb(record.kind), record.name);
        Ok(match record.with {
            Some(_) => format!("{done}. To get its skill back too, undo that under History"),
            None => done,
        })
    }
}

/// What pasted text says, before anything is done with it.
pub fn drafts(text: &str) -> Answer<Vec<ServerDraft>> {
    let drafts = understand(text).map_err(say)?;
    let shown = drafts.into_iter().map(|draft| ServerDraft {
        what: draft.link.shown(),
        values: values(&draft.link),
        name: draft
            .name
            .or_else(|| draft.link.suggested_name())
            .unwrap_or_default(),
    });
    Ok(shown.collect())
}

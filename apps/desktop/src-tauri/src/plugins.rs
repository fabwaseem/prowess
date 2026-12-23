// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Plugins in the window: what the agents have, what the public lists offer,
//! and changes, which the agents carry out themselves.

use crate::desk::{Answer, Desk, display, say, take};
use crate::look::visible;
use crate::topics::{group_of, tally};
use crate::view::FindingView;
use prowess_agents::detect;
use prowess_engine::{
    Accepted, Grain, PluginChange, PluginOffer, PluginOffers, PluginPlan, mark, momentum,
};
use prowess_plugins::{Keeper, Parts, Place, Plugin, Reach, SHELVES, Sign, looks_at, program};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ts_rs::TS;

const PART: usize = 60;
/// The engine decides whether there are newer lists.
const FRESH: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginRow {
    pub agent: String,
    pub id: String,
    pub name: String,
    pub market: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub enabled: bool,
    /// `user`, `project` or `local`.
    pub reach: String,
    /// Who decides about it: `user`, `account`, `agent` or `hand`.
    pub keeper: String,
    pub can_switch: bool,
    pub can_remove: bool,
    pub folder: Option<String>,
    pub parts: PluginParts,
}

/// Names of what is in a plugin.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginParts {
    pub skills: Vec<String>,
    pub commands: Vec<String>,
    pub subagents: Vec<String>,
    /// When, and what the agent then runs.
    pub hooks: Vec<(String, String)>,
    /// The name, and the command or address without keys.
    pub servers: Vec<(String, String)>,
    pub connectors: Vec<String>,
    pub languages: Vec<String>,
    pub programs: Vec<String>,
    pub code: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Plugins {
    pub plugins: Vec<PluginRow>,
    /// Those on this computer whose plugins Prowess can read, and whether
    /// their program is there to change them.
    pub agents: Vec<(String, bool)>,
    pub unreadable: Vec<String>,
}

/// The danger signs of an installed plugin.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginSigns {
    pub agent: String,
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub findings: Vec<FindingView>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PluginOrder {
    #[default]
    Popular,
    Trending,
    Name,
    Publisher,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginQuery {
    pub words: String,
    /// Whose plugins are of any use here.
    pub agents: Vec<String>,
    /// The one of them that is chosen.
    pub agent: Option<String>,
    pub group: Option<String>,
    pub order: PluginOrder,
    /// Those to leave out, as the agent and the id.
    pub without: Vec<(String, String)>,
    /// How many of them are shown already.
    pub from: usize,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginShelf {
    pub fitting: usize,
    /// How many would fit for each agent, and who is behind its list.
    pub agents: Vec<PluginSource>,
    /// How many would fit in each group, and in all groups together.
    pub groups: Vec<(String, usize)>,
    pub in_all_groups: usize,
    /// It is known how much some have grown.
    pub trending: bool,
    pub cards: Vec<PluginCard>,
    /// Lists that could not be had.
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginSource {
    pub agent: String,
    pub fitting: usize,
    pub about: String,
}

/// A plugin that can be installed.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginCard {
    /// Its place in the list, to name it by.
    pub number: usize,
    pub agent: String,
    /// As it will be called once it is installed, if that is known.
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: Option<String>,
    pub category: Option<String>,
    #[ts(type = "number | null")]
    pub stars: Option<u64>,
    /// Counted by the maker of the agent.
    #[ts(type = "number | null")]
    pub installs: Option<u64>,
    /// Those of the last week counted, if it has grown and that is known.
    #[ts(type = "number | null")]
    pub week: Option<u64>,
    /// Where its files are, for people to read.
    pub source: String,
    /// Why Prowess cannot install it.
    pub closed: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum PluginRequest {
    /// One from the list that was shown last.
    Install {
        number: usize,
        id: String,
        reach: String,
    },
    /// One that the project file lists.
    Listed {
        agent: String,
        id: String,
    },
    Enable {
        agent: String,
        id: String,
    },
    Disable {
        agent: String,
        id: String,
    },
    Remove {
        agent: String,
        id: String,
    },
    Update {
        agent: String,
        id: String,
    },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginPlanView {
    pub id: u32,
    pub agent: String,
    pub plugin: String,
    pub name: String,
    /// `install`, `enable`, `disable`, `remove` or `update`.
    pub kind: String,
    pub reach: String,
    pub source: Option<String>,
    pub revision: Option<String>,
    pub parts: PluginParts,
    pub findings: Vec<FindingView>,
    /// What Prowess will run, in words.
    pub commands: Vec<String>,
    pub refused: Vec<String>,
    pub critical: bool,
}

/// All that can be installed, once somebody asked for it.
pub(crate) struct PluginShelves {
    since: Instant,
    offers: Vec<Item>,
    missing: Vec<String>,
}

struct Item {
    one: PluginOffer,
    group: &'static str,
    /// Its name for people, in lower case.
    name: String,
    /// Everything that is searched, in lower case.
    text: String,
}

impl Item {
    fn new(one: PluginOffer) -> Self {
        let offer = &one.offer;
        let more = [&offer.title, &offer.author, &offer.category];
        let more: Vec<&str> = more.into_iter().filter_map(Option::as_deref).collect();
        let text = format!("{} {} {}", offer.name, more.join(" "), offer.description);
        let name = offer.title.as_ref().unwrap_or(&offer.name).to_lowercase();
        Self {
            group: group_of(
                &offer.name.to_lowercase(),
                &offer.description.to_lowercase(),
            ),
            text: text.to_lowercase(),
            name,
            one,
        }
    }
}

impl PluginShelves {
    fn new(found: PluginOffers) -> Self {
        Self {
            since: Instant::now(),
            offers: found.offers.into_iter().map(Item::new).collect(),
            missing: found.missing,
        }
    }

    fn find(&self, query: &PluginQuery) -> PluginShelf {
        let words = query.words.trim().to_lowercase();
        let words: Vec<&str> = words.split_whitespace().collect();
        let all = self.offers.iter().enumerate();
        let is_left_out = |one: &PluginOffer| {
            let mut left_out = query.without.iter();
            left_out.any(|(agent, id)| agent == one.agent && *id == id_of(one))
        };
        let mut fitting: Vec<_> = all
            .filter(|(_, item)| query.agents.iter().any(|agent| agent == item.one.agent))
            .filter(|(_, item)| words.iter().all(|word| item.text.contains(word)))
            .filter(|(_, item)| !is_left_out(&item.one))
            .filter(|(_, item)| query.order != PluginOrder::Trending || rise(item).is_some())
            .collect();
        let in_group =
            |item: &Item| query.group.is_none() || query.group.as_deref() == Some(item.group);
        let agents = SHELVES.iter().map(|shelf| PluginSource {
            agent: shelf.agent.into(),
            fitting: fitting
                .iter()
                .filter(|(_, item)| item.one.agent == shelf.agent && in_group(item))
                .count(),
            about: shelf.about.into(),
        });
        let agents = agents.filter(|source| source.fitting > 0).collect();
        if let Some(agent) = &query.agent {
            fitting.retain(|(_, item)| item.one.agent == agent);
        }
        let in_all_groups = fitting.len();
        let groups = tally(fitting.iter().map(|(_, item)| item.group));
        fitting.retain(|(_, item)| in_group(item));
        match query.order {
            PluginOrder::Popular => {}
            PluginOrder::Trending => fitting.sort_by_key(|(_, item)| Reverse(rise(item))),
            PluginOrder::Name => fitting.sort_by_key(|(_, item)| &item.name),
            PluginOrder::Publisher => {
                // Those that do not say who made them come last.
                fitting.sort_by_key(|(_, item)| {
                    let author = item.one.offer.author.as_ref();
                    (author.is_none(), author.map(|author| author.to_lowercase()))
                });
            }
        }
        // Those with the word in their name first.
        if !words.is_empty() {
            fitting.sort_by_key(|(_, item)| {
                !words
                    .iter()
                    .all(|word| item.name.contains(word) || item.one.offer.name.contains(word))
            });
        }
        let part = fitting.iter().skip(query.from).take(PART);
        PluginShelf {
            fitting: fitting.len(),
            agents,
            groups,
            in_all_groups,
            trending: self.offers.iter().any(|item| {
                item.one.offer.week.is_some()
                    && query.agents.iter().any(|agent| agent == item.one.agent)
            }),
            cards: part
                .map(|(number, item)| PluginCard::new(*number, &item.one))
                .collect(),
            missing: self.missing.iter().map(|text| visible(text)).collect(),
        }
    }
}

fn rise(item: &Item) -> Option<u64> {
    momentum(
        item.one.offer.week,
        item.one.offer.installs,
        Grain::Installs,
    )
}

/// As the agent will call it once it is installed, if that is known.
fn id_of(one: &PluginOffer) -> String {
    if one.market.is_empty() {
        one.offer.name.clone()
    } else {
        format!("{}@{}", one.offer.name, one.market)
    }
}

/// Without what every address has.
fn plain(url: &str) -> String {
    let url = url.strip_prefix("https://").unwrap_or(url);
    let url = url.strip_prefix("github.com/").unwrap_or(url);
    visible(url.strip_suffix(".git").unwrap_or(url))
}

impl PluginCard {
    fn new(number: usize, one: &PluginOffer) -> Self {
        let PluginOffer {
            agent,
            market,
            offer,
        } = one;
        let some = |text: &Option<String>| text.as_deref().map(visible);
        Self {
            number,
            agent: (*agent).into(),
            id: id_of(one),
            name: visible(offer.title.as_ref().unwrap_or(&offer.name)),
            description: visible(&offer.description),
            author: some(&offer.author),
            category: some(&offer.category),
            stars: offer.stars,
            installs: offer.installs,
            week: offer.week,
            source: match &offer.place {
                Place::Git { url, .. } => plain(url),
                Place::Folder { path } => display(path),
                Place::Closed { .. } => market.clone(),
            },
            closed: match &offer.place {
                Place::Closed { why } => Some(why.clone()),
                _ => None,
            },
        }
    }
}

impl From<&Parts> for PluginParts {
    fn from(parts: &Parts) -> Self {
        let names = |names: &[String]| names.iter().map(|name| visible(name)).collect();
        let hook = |hook: &prowess_plugins::Hook| (visible(&hook.event), visible(&hook.what));
        let server = |server: &prowess_servers::Entry| {
            let what = server.link.as_ref().map(prowess_servers::Link::shown);
            (
                visible(&server.name),
                visible(&what.unwrap_or_else(|why| (*why).to_string())),
            )
        };
        Self {
            skills: names(&parts.skills),
            commands: names(&parts.commands),
            subagents: names(&parts.agents),
            hooks: parts.hooks.iter().map(hook).collect(),
            servers: parts.servers.iter().map(server).collect(),
            connectors: names(&parts.connectors),
            languages: names(&parts.languages),
            programs: names(&parts.programs),
            code: names(&parts.code),
        }
    }
}

impl From<&Plugin> for PluginRow {
    fn from(plugin: &Plugin) -> Self {
        Self {
            agent: plugin.agent.into(),
            id: plugin.id.clone(),
            name: visible(&plugin.name),
            market: plugin.market.as_deref().map(visible),
            version: plugin.version.as_deref().map(visible),
            description: plugin.description.as_deref().map(visible),
            enabled: plugin.enabled,
            reach: plugin.reach.word().into(),
            keeper: match plugin.keeper {
                Keeper::User => "user",
                Keeper::Account => "account",
                Keeper::Agent => "agent",
                Keeper::Hand => "hand",
            }
            .into(),
            can_switch: plugin.can_switch(),
            can_remove: plugin.can_remove(),
            folder: plugin.path.as_deref().map(display),
            parts: (&plugin.parts).into(),
        }
    }
}

impl From<&Sign> for FindingView {
    fn from(sign: &Sign) -> Self {
        Self {
            id: None,
            accepted: false,
            severity: sign.severity.label().into(),
            title: visible(&sign.title),
            place: visible(&sign.place),
            evidence: visible(&sign.evidence),
            advice: visible(&sign.advice),
        }
    }
}

/// A mark holds as long as no file of the plugin changes.
fn plugin_findings(
    plugin: &Plugin,
    signs: &[Sign],
    checksum: &str,
    accepted: &Accepted,
) -> Vec<FindingView> {
    let view = |sign: &Sign| {
        let id = mark(&[
            "plugin",
            plugin.agent,
            &plugin.id,
            &sign.rule,
            &sign.place,
            &sign.evidence,
            checksum,
        ]);
        FindingView::from(sign).marked(id, accepted)
    };
    signs.iter().map(view).collect()
}

impl PluginPlanView {
    fn new(id: u32, plan: &PluginPlan) -> Self {
        Self {
            id,
            agent: plan.agent.into(),
            plugin: plan.id.clone(),
            name: visible(&plan.name),
            kind: match plan.change {
                None => "install",
                Some(PluginChange::Enable) => "enable",
                Some(PluginChange::Disable) => "disable",
                Some(PluginChange::Remove) => "remove",
                Some(PluginChange::Update) => "update",
            }
            .into(),
            reach: plan.reach.word().into(),
            source: plan.source.as_deref().map(visible),
            revision: plan.revision.clone(),
            parts: (&plan.parts).into(),
            findings: plan.signs.iter().map(FindingView::from).collect(),
            commands: plan.commands().iter().map(|line| visible(line)).collect(),
            refused: plan.refused().iter().map(ToString::to_string).collect(),
            critical: plan.is_critical(),
        }
    }
}

impl PluginRequest {
    fn id(&self) -> &str {
        match self {
            Self::Install { id, .. }
            | Self::Listed { id, .. }
            | Self::Enable { id, .. }
            | Self::Disable { id, .. }
            | Self::Remove { id, .. }
            | Self::Update { id, .. } => id,
        }
    }
}

impl Desk {
    pub fn plugins(&self) -> Answer<Plugins> {
        let found = self.engine.plugins(&self.context()?);
        let env = self.engine.environment();
        let has = |id: &str| found.plugins.iter().any(|plugin| plugin.agent == id);
        let agents = detect(env)
            .into_iter()
            .filter(|one| looks_at(one.agent.id) && (one.found() || has(one.agent.id)))
            .map(|one| (one.agent.id.into(), program(env, one.agent.id).is_some()))
            .collect();
        let problem = |(path, reason): &(PathBuf, String)| format!("{}: {reason}", display(path));
        Ok(Plugins {
            plugins: found.plugins.iter().map(PluginRow::from).collect(),
            agents,
            unreadable: found.unreadable.iter().map(problem).collect(),
        })
    }

    /// Reads every file of every plugin, so it takes longer than the list.
    pub fn plugin_signs(&self) -> Answer<Vec<PluginSigns>> {
        let found = self.engine.plugins(&self.context()?);
        let accepted = self.accepted()?;
        let checked = self.engine.all_plugin_signs(found.plugins);
        self.keep_facts();
        Ok(checked
            .iter()
            .map(|(plugin, signs, checksum)| PluginSigns {
                agent: plugin.agent.into(),
                id: plugin.id.clone(),
                name: visible(&plugin.name),
                enabled: plugin.enabled,
                findings: plugin_findings(plugin, signs, checksum, &accepted),
            })
            .collect())
    }

    fn plugin_shelves(&self) -> Arc<PluginShelves> {
        let known = self.state().plugin_shelves.clone();
        if let Some(known) = known.filter(|k| k.since.elapsed() < FRESH && k.missing.is_empty()) {
            return known;
        }
        let agents: Vec<_> = SHELVES.iter().map(|shelf| shelf.agent).collect();
        let shelves = Arc::new(PluginShelves::new(self.engine.plugin_offers(&agents)));
        self.state().plugin_shelves = Some(shelves.clone());
        shelves
    }

    pub fn discover_plugins(&self, query: &PluginQuery) -> PluginShelf {
        // More of a list has to be of the same list.
        let shown = self.state().plugin_shelves.clone();
        let shelves = shown.filter(|_| query.from > 0);
        shelves.unwrap_or_else(|| self.plugin_shelves()).find(query)
    }

    pub fn plan_plugin(&self, request: PluginRequest) -> Answer<PluginPlanView> {
        self.state().pending_plugins.clear();
        self.add_plugin_plan(request)
    }

    /// Many changes to approve together, and why others are not possible.
    pub fn plan_plugins(&self, requests: Vec<PluginRequest>) -> (Vec<PluginPlanView>, Vec<String>) {
        self.state().pending_plugins.clear();
        let mut plans = Vec::new();
        let mut failed = Vec::new();
        for request in requests {
            let id = request.id().to_string();
            match self.add_plugin_plan(request) {
                Ok(plan) => plans.push(plan),
                Err(error) => failed.push(format!("{id}: {error}")),
            }
        }
        (plans, failed)
    }

    fn add_plugin_plan(&self, request: PluginRequest) -> Answer<PluginPlanView> {
        let context = self.context()?;
        let (agent, id, change) = match request {
            PluginRequest::Install { number, id, reach } => {
                let shelves = self.state().plugin_shelves.clone();
                let offer = shelves
                    .as_ref()
                    .and_then(|shelves| shelves.offers.get(number))
                    .map(|item| &item.one)
                    .filter(|offer| PluginCard::new(number, offer).id == id)
                    .ok_or("the list has changed meanwhile; search again")?;
                let reach = match reach.as_str() {
                    "user" => Reach::User,
                    "project" => Reach::Project,
                    "local" => Reach::Local,
                    _ => return Err("this is no place for a plugin".into()),
                };
                let plan = self.engine.plan_plugin_install(&context, offer, reach);
                return Ok(self.keep_plugin_plan(plan.map_err(say)?, context));
            }
            PluginRequest::Listed { agent, id } => {
                let plan = self.engine.plan_listed_plugin(&context, &agent, &id);
                return Ok(self.keep_plugin_plan(plan.map_err(say)?, context));
            }
            PluginRequest::Enable { agent, id } => (agent, id, PluginChange::Enable),
            PluginRequest::Disable { agent, id } => (agent, id, PluginChange::Disable),
            PluginRequest::Remove { agent, id } => (agent, id, PluginChange::Remove),
            PluginRequest::Update { agent, id } => (agent, id, PluginChange::Update),
        };
        let plan = self
            .engine
            .plan_plugin_change(&context, &agent, &id, change);
        Ok(self.keep_plugin_plan(plan.map_err(say)?, context))
    }

    fn keep_plugin_plan(
        &self,
        plan: PluginPlan,
        context: prowess_engine::ScopeContext,
    ) -> PluginPlanView {
        let mut state = self.state();
        state.last_id += 1;
        let view = PluginPlanView::new(state.last_id, &plan);
        let id = state.last_id;
        state.pending_plugins.push((id, plan, context));
        view
    }

    /// Returns the files that are not as they were shown.
    pub fn apply_plugin(&self, id: u32, allow_critical: bool) -> Answer<Vec<String>> {
        let (plan, context) = take(&mut self.state().pending_plugins, id)?;
        let _changing = self.no_changes();
        let done = self.engine.apply_plugin(&context, &plan, allow_critical);
        let done = done.map_err(say)?;
        Ok(done.different.iter().map(|path| visible(path)).collect())
    }

    /// The folder of an installed plugin. The page names a plugin, not a
    /// folder.
    pub fn plugin_folder(&self, agent: &str, id: &str) -> Answer<PathBuf> {
        let found = self.engine.plugins(&self.context()?).plugins;
        let mut fitting = found.into_iter().filter(|p| p.agent == agent && p.id == id);
        let folder = fitting.find_map(|plugin| plugin.path);
        folder.ok_or_else(|| "this plugin has no folder here".into())
    }
}

/// Where people manage what their account is connected to.
pub fn connectors_page(agent: &str) -> Option<&'static str> {
    match agent {
        "claude-code" => Some("https://claude.ai/customize/connectors"),
        "codex" => Some("https://chatgpt.com/apps"),
        _ => None,
    }
}

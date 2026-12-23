//! Plugins in the window: what the agents have, what the public lists offer,
//! and changes, which the agents carry out themselves.

use crate::desk::{Answer, Desk, display, say};
use crate::look::visible;
use crate::view::FindingView;
use prowess_agents::detect;
use prowess_engine::{Accepted, PluginChange, PluginOffer, PluginOffers, PluginPlan, mark};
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

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginQuery {
    pub words: String,
    /// Whose plugins are of any use here.
    pub agents: Vec<String>,
    /// The one of them that is chosen.
    pub agent: Option<String>,
    /// How many of them are shown already.
    pub from: usize,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PluginShelf {
    pub fitting: usize,
    /// How many would fit for each agent, and who is behind its list.
    pub agents: Vec<PluginSource>,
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
    offers: Vec<(PluginOffer, String)>,
    missing: Vec<String>,
}

impl PluginShelves {
    fn new(found: PluginOffers) -> Self {
        let mut offers: Vec<_> = found.offers.into_iter().map(with_text).collect();
        // The large gallery would bury the others, so they take turns.
        let mut turns = std::collections::HashMap::new();
        offers.sort_by_key(|(one, _)| (one.agent, Reverse(one.offer.stars)));
        let mut offers: Vec<_> = offers
            .into_iter()
            .map(|one| {
                let turn = turns.entry(one.0.agent).or_insert(0_usize);
                *turn += 1;
                (*turn, one)
            })
            .collect();
        offers.sort_by_key(|(turn, _)| *turn);
        Self {
            since: Instant::now(),
            offers: offers.into_iter().map(|(_, one)| one).collect(),
            missing: found.missing,
        }
    }

    fn find(&self, query: &PluginQuery) -> PluginShelf {
        let words = query.words.trim().to_lowercase();
        let words: Vec<&str> = words.split_whitespace().collect();
        let all = self.offers.iter().enumerate();
        let mut fitting: Vec<_> = all
            .filter(|(_, (one, _))| query.agents.iter().any(|agent| agent == one.agent))
            .filter(|(_, (_, text))| words.iter().all(|word| text.contains(word)))
            .collect();
        let agents = SHELVES.iter().map(|shelf| PluginSource {
            agent: shelf.agent.into(),
            fitting: fitting
                .iter()
                .filter(|(_, (one, _))| one.agent == shelf.agent)
                .count(),
            about: shelf.about.into(),
        });
        let agents = agents.filter(|source| source.fitting > 0).collect();
        if let Some(agent) = &query.agent {
            fitting.retain(|(_, (one, _))| one.agent == agent);
        }
        // Those with the word in their name first.
        if !words.is_empty() {
            fitting.sort_by_key(|(_, (one, _))| {
                let name = one.offer.name.to_lowercase();
                !words.iter().all(|word| name.contains(word))
            });
        }
        let part = fitting.iter().skip(query.from).take(PART);
        PluginShelf {
            fitting: fitting.len(),
            agents,
            cards: part
                .map(|(number, (one, _))| PluginCard::new(*number, one))
                .collect(),
            missing: self.missing.iter().map(|text| visible(text)).collect(),
        }
    }
}

/// With everything that is searched, in lower case.
fn with_text(one: PluginOffer) -> (PluginOffer, String) {
    let offer = &one.offer;
    let more = [&offer.title, &offer.author, &offer.category];
    let more: Vec<&str> = more.into_iter().filter_map(Option::as_deref).collect();
    let text = format!("{} {} {}", offer.name, more.join(" "), offer.description);
    let text = text.to_lowercase();
    (one, text)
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
            id: if market.is_empty() {
                offer.name.clone()
            } else {
                format!("{}@{market}", offer.name)
            },
            name: visible(offer.title.as_ref().unwrap_or(&offer.name)),
            description: visible(&offer.description),
            author: some(&offer.author),
            category: some(&offer.category),
            stars: offer.stars,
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
            sign.rule,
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
        let context = self.context()?;
        let (agent, id, change) = match request {
            PluginRequest::Install { number, id, reach } => {
                let shelves = self.state().plugin_shelves.clone();
                let offer = shelves
                    .as_ref()
                    .and_then(|shelves| shelves.offers.get(number))
                    .map(|(offer, _)| offer)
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
        state.pending_plugin = Some((state.last_id, plan, context));
        view
    }

    /// Returns the files that are not as they were shown.
    pub fn apply_plugin(&self, id: u32, allow_critical: bool) -> Answer<Vec<String>> {
        let mut state = self.state();
        let pending = state.pending_plugin.take_if(|(pending, ..)| *pending == id);
        drop(state);
        let (_, plan, context) = pending.ok_or("this plan is no longer current; make a new one")?;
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

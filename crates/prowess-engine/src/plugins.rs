// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Plugins of the agents: what they have, what is offered, and changing it
//! with the agents' own commands.
//!
//! These changes are not in Prowess's history. The agents keep their own
//! record, and only they know all that belongs to a plugin.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::fsx::write_atomic;
use crate::ops::parallel;
use crate::policy::Violation;
use crate::wanted_plugins::Listed;
use prowess_agents::{Scope, find as find_agent};
use prowess_audit::Severity;
use prowess_core::{FileSet, Limits, sha256_hex};
use prowess_plugins::{
    Found, Offer, Order, Orders, Parts, Place, Plugin, PluginError, Reach, SHELVES, Shelf, Sign,
    counts, find, gallery, growth, markets, own_name, parts, program, signs, understand,
};
use prowess_source::{Requested, Snapshot, SourceSpec};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::convert::Infallible;
use std::path::Path;

/// Made from the numbers of Anthropic, for the plugins that they are about.
const GROWTH: &str =
    "https://raw.githubusercontent.com/fabwaseem/prowess/catalogue/plugin-growth.json";
/// Gemini's gallery is the largest, with some 7 MB.
const LARGEST: u64 = 32 * 1024 * 1024;

/// A plugin that can be installed.
#[derive(Debug, Clone, Serialize)]
pub struct PluginOffer {
    pub agent: &'static str,
    /// The marketplace, as the agent calls it. Empty for a gallery of
    /// repositories.
    pub market: String,
    #[serde(flatten)]
    pub offer: Offer,
}

impl PluginOffer {
    /// What the agent calls it once it is installed.
    pub fn id(&self) -> String {
        if self.market.is_empty() {
            self.offer.name.clone()
        } else {
            format!("{}@{}", self.offer.name, self.market)
        }
    }
}

#[derive(Debug, Default)]
pub struct PluginOffers {
    pub offers: Vec<PluginOffer>,
    /// Lists that could not be had, and why.
    pub missing: Vec<String>,
}

/// What to do with a plugin that is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginChange {
    Enable,
    Disable,
    Remove,
    Update,
}

/// What will happen, for the user to agree to.
#[derive(Debug, Clone)]
pub struct PluginPlan {
    pub agent: &'static str,
    pub id: String,
    pub name: String,
    /// `None` for an install.
    pub change: Option<PluginChange>,
    pub reach: Reach,
    pub parts: Parts,
    pub signs: Vec<Sign>,
    /// The commit that was looked at.
    pub revision: Option<String>,
    /// Where it comes from, for an install.
    pub source: Option<String>,
    pub violations: Vec<Violation>,
    orders: Orders,
    /// What was looked at, to compare with what the agent then installs.
    files: Option<FileSet>,
}

/// What came of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PluginDone {
    /// Files that are not as they were when the user agreed.
    pub different: Vec<String>,
}

impl PluginPlan {
    /// The commands, in words.
    pub fn commands(&self) -> Vec<String> {
        self.orders.shown()
    }

    pub fn is_critical(&self) -> bool {
        self.change.is_none()
            && self
                .signs
                .iter()
                .any(|sign| sign.severity == Severity::Critical)
    }

    pub fn refused(&self) -> Vec<Violation> {
        let all = self.violations.iter().cloned();
        all.filter(|violation| violation.enforced).collect()
    }
}

fn check(plugin: &Plugin) -> (Vec<Sign>, String) {
    let files = plugin.path.as_deref().filter(|path| path.is_dir());
    // One with too many files is judged by what it says it has.
    let files = files.and_then(|path| FileSet::from_dir(path, &Limits::default()).ok());
    let checksum = files.as_ref().map(FileSet::checksum).unwrap_or_default();
    (signs(&plugin.parts, files.as_ref()), checksum)
}

/// The most popular of each agent first. Installs and stars cannot be compared,
/// and one large list would bury the others, so the agents take turns.
fn in_turns(mut offers: Vec<PluginOffer>) -> Vec<PluginOffer> {
    offers.sort_by_key(|one| (one.agent, Reverse((one.offer.installs, one.offer.stars))));
    let mut turns: HashMap<&str, usize> = HashMap::new();
    let mut numbered: Vec<_> = offers
        .into_iter()
        .map(|one| {
            let turn = turns.entry(one.agent).or_default();
            *turn += 1;
            (*turn, one)
        })
        .collect();
    numbered.sort_by_key(|(turn, _)| *turn);
    numbered.into_iter().map(|(_, one)| one).collect()
}

fn project(context: &ScopeContext) -> Option<&Path> {
    (context.scope == Scope::Project).then_some(context.base.as_path())
}

/// `https://…@commit#folder`, as Grok reads it.
fn address(place: &Place, commit: Option<&str>) -> String {
    match place {
        Place::Git { url, path, .. } => {
            let commit = commit.map(|id| format!("@{id}")).unwrap_or_default();
            let part = if path.is_empty() { "" } else { "#" };
            format!("{url}{commit}{part}{path}")
        }
        Place::Folder { path } => path.display().to_string(),
        Place::Closed { .. } => String::new(),
    }
}

fn repository(place: &Place) -> Option<&str> {
    match place {
        Place::Git { url, .. } => Some(url),
        _ => None,
    }
}

impl Engine {
    /// Every plugin of this user, and those of the project if it is one.
    pub fn plugins(&self, context: &ScopeContext) -> Found {
        find(&self.env, project(context))
    }

    /// Everything that is known about a plugin's danger, with all its files.
    pub fn plugin_signs(&self, plugin: &Plugin) -> Vec<Sign> {
        check(plugin).0
    }

    /// The same for many at once, with a checksum of what was looked at.
    pub fn all_plugin_signs(&self, plugins: Vec<Plugin>) -> Vec<(Plugin, Vec<Sign>, String)> {
        let known = |plugin: &Plugin| {
            let Some(folder) = &plugin.path else {
                return check(plugin);
            };
            // Some of what is in one is said elsewhere.
            let parts = format!("{:?}", plugin.parts);
            let what = format!("signs {}", sha256_hex(parts.as_bytes()));
            let found = self.fact(folder, &what, || Ok::<_, Infallible>(check(plugin)));
            found.unwrap_or_else(|never| match never {})
        };
        let checked = parallel(plugins, known).into_iter();
        checked
            .map(|(plugin, (signs, checksum))| (plugin, signs, checksum))
            .collect()
    }

    /// Adds how often each was installed. Without it the list is still good.
    fn count(&self, shelf: &Shelf, offers: &mut [PluginOffer]) -> Result<(), String> {
        let Some(public) = shelf.counts else {
            return Ok(());
        };
        let address = match &self.plugin_lists {
            Some(base) => format!("{base}/{}-installs.json", shelf.agent),
            None => public.into(),
        };
        let copy = format!("{}-installs.json", shelf.agent);
        let copy = self.cache_path().join("plugins").join(copy);
        let installs = self.newest(&address, &copy, LARGEST, |text| {
            let text = std::str::from_utf8(text).map_err(|error| error.to_string())?;
            counts(text).map_err(|error| error.to_string())
        })?;
        for one in offers.iter_mut() {
            one.offer.installs = installs.get(&one.offer.name).copied();
        }
        self.count_week(shelf, offers);
        Ok(())
    }

    /// The app offers this only if it is there, so nobody misses it.
    fn count_week(&self, shelf: &Shelf, offers: &mut [PluginOffer]) {
        let address = match &self.plugin_lists {
            Some(base) => format!("{base}/{}-growth.json", shelf.agent),
            None => GROWTH.into(),
        };
        let copy = format!("{}-growth.json", shelf.agent);
        let copy = self.cache_path().join("plugins").join(copy);
        let week = self.newest(&address, &copy, LARGEST, |text| {
            let text = std::str::from_utf8(text).map_err(|error| error.to_string())?;
            growth(text).map_err(|error| error.to_string())
        });
        let week = week.unwrap_or_default();
        for one in offers {
            one.offer.week = week.get(&one.offer.name).copied();
        }
    }

    fn shelf(&self, shelf: &Shelf) -> Result<Vec<PluginOffer>, String> {
        let address = match &self.plugin_lists {
            Some(base) => format!("{base}/{}.json", shelf.agent),
            None => shelf.address.into(),
        };
        let copy = self.cache_path().join("plugins").join(shelf.agent);
        let copy = copy.with_extension("json");
        let offers = self.newest(&address, &copy, LARGEST, |text| {
            let text = std::str::from_utf8(text).map_err(|error| error.to_string())?;
            let offers = if shelf.market.is_empty() {
                gallery(text)
            } else {
                understand(text, shelf.source).map(|market| market.offers)
            };
            offers.map_err(|error| error.to_string())
        })?;
        let offer = |offer| PluginOffer {
            agent: shelf.agent,
            market: shelf.market.into(),
            offer,
        };
        Ok(offers.into_iter().map(offer).collect())
    }

    /// What the public lists and the user's own marketplaces offer, for these
    /// agents. The most popular first.
    pub fn plugin_offers(&self, agents: &[&str]) -> PluginOffers {
        let wanted = |agent: &str| agents.contains(&agent);
        let shelves: Vec<_> = SHELVES.iter().filter(|s| wanted(s.agent)).collect();
        let mut found = PluginOffers::default();
        let read = |shelf: &&Shelf| {
            self.shelf(shelf).map(|mut offers| {
                let counted = self.count(shelf, &mut offers);
                (offers, counted)
            })
        };
        for (shelf, offers) in parallel(shelves, read) {
            let name = find_agent(shelf.agent).map_or(shelf.agent, |agent| agent.name);
            match offers {
                Ok((offers, counted)) => {
                    found.offers.extend(offers);
                    if let Err(error) = counted {
                        let what = format!("{name}, how often each was installed: {error}");
                        found.missing.push(what);
                    }
                }
                Err(error) => found.missing.push(format!("{name}: {error}")),
            }
        }
        for market in markets(&self.env) {
            let is_shelf = |s: &Shelf| s.agent == market.agent && s.market == market.name;
            if !wanted(market.agent) || SHELVES.iter().any(is_shelf) {
                continue;
            }
            match market.read() {
                Ok(list) => found
                    .offers
                    .extend(list.offers.into_iter().map(|offer| PluginOffer {
                        agent: market.agent,
                        market: market.name.clone(),
                        offer,
                    })),
                Err(error) => found.missing.push(format!("{}: {error}", market.name)),
            }
        }
        found.offers = in_turns(found.offers);
        found
    }

    /// The files of a plugin that is not installed, and their commit.
    fn plugin_files(&self, place: &Place) -> Result<(FileSet, Option<String>), EngineError> {
        match place {
            Place::Folder { path } => {
                let files = FileSet::from_dir(path, &Limits::default());
                let files = files.map_err(|source| EngineError::Files {
                    name: path.display().to_string(),
                    source,
                })?;
                Ok((files, None))
            }
            Place::Closed { why } => Err(PluginError::Cannot(format!(
                "{why}, so Prowess cannot look inside before it is installed"
            ))
            .into()),
            Place::Git {
                url,
                path,
                revision,
            } => {
                let spec = SourceSpec::parse(url)?;
                let requested = match revision {
                    None => Requested::Default,
                    Some(id) if is_commit(id) => Requested::Commit(id.clone()),
                    Some(name) => Requested::Ref(name.clone()),
                };
                let commit = match &requested {
                    Requested::Commit(id) => id.clone(),
                    _ => {
                        let refs = self.git.refs_for(url, std::iter::once(&requested))?;
                        refs.resolve(&requested)?.revision
                    }
                };
                let snapshot = Snapshot::open_unlisted(&self.git, &spec.origin, Some(&commit))?;
                Ok((snapshot.load_folder(path)?, Some(commit)))
            }
        }
    }

    pub fn plan_plugin_install(
        &self,
        context: &ScopeContext,
        offer: &PluginOffer,
        reach: Reach,
    ) -> Result<PluginPlan, EngineError> {
        let PluginOffer {
            agent,
            market,
            offer,
        } = offer;
        let agent = *agent;
        self.program_of(agent)?;
        let (files, revision) = self.plugin_files(&offer.place)?;
        let parts = parts(&files);
        let mut signs = signs(&parts, Some(&files));
        let fixed = matches!(&offer.place, Place::Git { revision: Some(id), .. } if is_commit(id));
        let is_git = matches!(offer.place, Place::Git { .. });
        if is_git && !fixed {
            signs.push(Sign {
                severity: Severity::Info,
                rule: "plugin-moving".into(),
                title: "Its author can change it at any time".into(),
                place: String::new(),
                evidence: String::new(),
                advice: "The list names no fixed version, so an update can bring anything. Prowess compares what is installed now with what you see here.".into(),
            });
        }
        let is_gallery = market.is_empty();
        let shelf = SHELVES
            .iter()
            .find(|s| s.agent == agent && s.market == market);
        let known = markets(&self.env)
            .iter()
            .any(|one| one.agent == agent && one.name == *market);
        // Grok knows no names of marketplaces here, only addresses.
        let is_grok = agent == "grok";
        let order = Order::Install {
            id: match repository(&offer.place) {
                Some(_) if is_grok => address(&offer.place, revision.as_deref()),
                Some(url) if is_gallery => match own_name(&files) {
                    Some(name) if agent == "qwen-code" => format!("{url}:{name}"),
                    _ => url.into(),
                },
                _ => format!("{}@{market}", offer.name),
            },
            market: shelf
                .filter(|_| !known && !is_gallery && !is_grok)
                .map(|shelf| shelf.source.to_string()),
            // The very commit that was looked at.
            revision: revision.clone().filter(|_| is_gallery),
        };
        let source = match &offer.place {
            Place::Git { url, .. } => SourceSpec::parse(url)?.origin.id(),
            Place::Folder { path } => format!("path:{}", path.display()),
            Place::Closed { .. } => String::new(),
        };
        let violations =
            context
                .policies()?
                .check_plugin(&offer.name, agent, &source, fixed, &signs);
        Ok(PluginPlan {
            agent,
            id: if is_gallery || is_grok {
                parts.name.clone().unwrap_or_else(|| offer.name.clone())
            } else {
                format!("{}@{market}", offer.name)
            },
            name: offer.title.clone().unwrap_or_else(|| offer.name.clone()),
            change: None,
            reach,
            parts,
            signs,
            revision,
            source: Some(source),
            violations,
            orders: Orders::new(agent, &order, reach, &context.base)?,
            files: Some(files),
        })
    }

    pub fn plan_plugin_change(
        &self,
        context: &ScopeContext,
        agent: &str,
        id: &str,
        change: PluginChange,
    ) -> Result<PluginPlan, EngineError> {
        let found = self.plugins(context).plugins;
        let mut fitting = found.into_iter().filter(|p| p.agent == agent && p.id == id);
        // The one that is nearest to the project decides.
        let plugin = fitting.next();
        let plugin = fitting.fold(plugin, |a, b| match a {
            Some(a) if a.reach >= b.reach => Some(a),
            _ => Some(b),
        });
        let plugin = plugin.ok_or_else(|| EngineError::NotInstalled(id.into()))?;
        let may = match change {
            PluginChange::Enable | PluginChange::Disable => plugin.can_switch(),
            PluginChange::Remove | PluginChange::Update => plugin.can_remove(),
        };
        if !may {
            let why = if agent == "droid" {
                "Droid turns plugins on and off only in a conversation, with /plugins"
            } else {
                "it is not the agent's commands that decide about this plugin"
            };
            return Err(PluginError::Cannot(why.into()).into());
        }
        let id = plugin.id.clone();
        let order = match change {
            PluginChange::Enable => Order::Enable { id },
            PluginChange::Disable => Order::Disable { id },
            PluginChange::Remove => Order::Remove { id },
            PluginChange::Update => Order::Update { id },
        };
        let orders = Orders::new(plugin.agent, &order, plugin.reach, &context.base)?;
        if orders.need_program() {
            self.program_of(plugin.agent)?;
        }
        Ok(PluginPlan {
            agent: plugin.agent,
            orders,
            signs: match change {
                PluginChange::Enable => self.plugin_signs(&plugin),
                _ => Vec::new(),
            },
            id: plugin.id,
            name: plugin.name,
            change: Some(change),
            reach: plugin.reach,
            parts: plugin.parts,
            revision: None,
            source: None,
            violations: Vec::new(),
            files: None,
        })
    }

    fn program_of(&self, agent: &str) -> Result<(), EngineError> {
        let name = find_agent(agent).map_or(agent, |agent| agent.name);
        let missing = || {
            let why = format!(
                "the {name} command was not found on this computer, and only it can change its plugins"
            );
            PluginError::Cannot(why).into()
        };
        program(&self.env, agent).map(drop).ok_or_else(missing)
    }

    /// Lets the agent do it, and looks whether it did.
    pub fn apply_plugin(
        &self,
        context: &ScopeContext,
        plan: &PluginPlan,
        allow_critical: bool,
    ) -> Result<PluginDone, EngineError> {
        if !allow_critical && plan.is_critical() {
            return Err(EngineError::Blocked(vec![plan.name.clone()]));
        }
        let refused = plan.refused();
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused));
        }
        // Agents keep most of this for the user, whatever the project.
        let _guard = self.user().acquire()?;
        plan.orders.carry_out(&self.env, &|path, text| {
            write_atomic(path, text.as_bytes()).map_err(|error| error.to_string())
        })?;
        let found = self.plugins(context).plugins;
        let mut now = found
            .iter()
            .filter(|p| p.agent == plan.agent && p.id == plan.id);
        let now = now.find(|p| p.reach == plan.reach);
        let is_so = match plan.change {
            None | Some(PluginChange::Update) => now.is_some(),
            Some(PluginChange::Enable) => now.is_some_and(|p| p.enabled),
            Some(PluginChange::Disable) => now.is_none_or(|p| !p.enabled),
            Some(PluginChange::Remove) => now.is_none(),
        };
        if !is_so {
            let why = "the agent reported no problem, but nothing has changed. It may have a question: run its command in a terminal to see";
            return Err(PluginError::Cannot(why.into()).into());
        }
        // On and off is for each person to say, so it is not in the file.
        if matches!(plan.change, None | Some(PluginChange::Remove)) {
            let plugin = Listed {
                agent: plan.agent,
                id: plan.id.clone(),
            };
            self.note_plugin(context, &plugin)?;
        }
        let folder = now.and_then(|plugin| plugin.path.as_deref());
        Ok(PluginDone {
            different: match (&plan.files, folder) {
                (Some(files), Some(folder)) => different(files, folder),
                _ => Vec::new(),
            },
        })
    }
}

fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Files that the agent installed with another content than was shown. Agents
/// leave some out and add notes of their own, which is no difference. Nor are
/// line ends, which git changes on Windows.
fn different(shown: &FileSet, folder: &Path) -> Vec<String> {
    let lines = |bytes: &[u8]| {
        let text = bytes.iter().copied();
        text.filter(|byte| *byte != b'\r').collect::<Vec<u8>>()
    };
    let changed = |(path, file): (&str, &prowess_core::FileEntry)| {
        let now = std::fs::read(folder.join(path)).ok()?;
        (now != file.bytes && lines(&now) != lines(&file.bytes)).then(|| path.to_string())
    };
    shown.iter().filter_map(changed).collect()
}

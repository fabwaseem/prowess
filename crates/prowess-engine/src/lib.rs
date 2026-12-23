// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Everything that changes state: plans, transactions, the lockfile, history,
//! diagnostics and the search catalogue. It never prints and never prompts.

mod accepted;
mod adopt;
mod alike;
mod author;
mod catalog;
mod context;
mod cost;
mod doctor;
mod download;
mod error;
mod find;
mod foreign;
mod fsx;
mod growth;
mod hooks;
mod instructions;
mod inventory;
mod kept;
mod keys;
mod known;
mod labels;
mod links;
mod lockfile;
mod look;
mod make_plugin;
mod manifest;
mod migrate;
mod news;
mod opinion;
mod ops;
mod parts_list;
mod plan;
mod plugins;
mod policy;
mod popular;
mod publish;
mod recommend;
mod related;
mod report;
mod resolve;
mod server_list;
mod servers;
mod sets;
mod settings;
mod setup;
mod skill_test;
mod stack;
mod suggest;
#[cfg(test)]
mod tests;
mod tool_change;
mod transaction;
mod trial;
mod upkeep;
mod wanted;
mod wanted_plugins;
mod writing;

pub use accepted::{Accepted, mark};
pub use adopt::Adopted;
pub use author::{Packed, create_skill};
pub use catalog::{Catalog, Hit, SourceRow};
pub use context::{Engine, ScopeContext, find_project_root, find_projects};
pub use cost::{AgentCost, Part, PartKind};
pub use doctor::{Check, CheckLevel};
pub use error::EngineError;
pub use find::{Found, FoundLine, Place};
pub use foreign::{FOREIGN_FILES, Foreign};
pub use growth::{Grain, momentum};
pub use hooks::{AgentHook, HookList};
pub use instructions::{
    Instructed, InstructionChange, InstructionFile, InstructionText, Instructions, Share,
    ShareKind, SharePlan,
};
pub use inventory::{Installed, Inventory, TargetState, TargetStatus, Unmanaged};
pub use kept::Kept;
pub use keys::{KeptKeys, KeysPlan, KeysStep, KeysTo};
pub use labels::{Label, Labels};
pub use lockfile::{LockEntry, Lockfile};
pub use make_plugin::{Made, Recipe};
pub use manifest::{Drift, Manifest};
pub use migrate::Migration;
pub use opinion::{Model, Opinion, Point, Question, Topic, Verdict};
pub use ops::{Copies, Fetched, Selection, UpdateCheck, UpdateState};
pub use parts_list::{Component, PartOf};
pub use plan::{Action, FileChanges, Plan, PlanItem, Problem, ProblemKind, TargetPlan};
pub use plugins::{PluginChange, PluginDone, PluginOffer, PluginOffers, PluginPlan};
pub use policy::{Policies, Subject, Violation, now};
pub use popular::{Popular, PopularSkill};
pub use publish::{Change, NewVersion, Release};
pub use recommend::{Recommendations, Recommended};
pub use related::{Companion, Relation, Why};
pub use resolve::{Reason, Requirement};
pub use server_list::{ListedServer, ServerListing};
pub use servers::{
    ServerAction, ServerCopy, ServerList, ServerPlan, ServerRecord, ServerStep, Skipped, StepKind,
};
pub use sets::{Member, MemberState, SetChange, SetPlan, SetState, Switched, ToolSet};
pub use setup::{Missing, SavedSetup, SetupPlan};
pub use skill_test::{Case, MOST_QUESTIONS, SkillTest, Tried};
pub use stack::{Technology, technologies};
pub use suggest::{Suggestion, Wanted, WishKind};
pub use tool_change::ToolChange;
pub use transaction::{HistoryItem, HistoryRecord};
pub use trial::{CheckedSkill, SkillChange, TrialPlan, TrialReport};
pub use upkeep::{CheckedServer, UpkeepReport};
pub use wanted::{ServerDrift, WantedServers};
pub use wanted_plugins::{Listed, WantedPlugins};
pub use writing::{CheckedText, OwnText};

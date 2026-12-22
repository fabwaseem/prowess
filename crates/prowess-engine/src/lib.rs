//! Everything that changes state: plans, transactions, the lockfile, history,
//! diagnostics and the search catalogue. It never prints and never prompts.

mod adopt;
mod author;
mod catalog;
mod context;
mod doctor;
mod error;
mod fsx;
mod inventory;
mod lockfile;
mod manifest;
mod ops;
mod plan;
mod policy;
mod resolve;
mod settings;
mod stack;
mod suggest;
#[cfg(test)]
mod tests;
mod transaction;

pub use author::{Packed, create_skill};
pub use catalog::{Catalog, Hit, SourceRow};
pub use context::{Engine, ScopeContext, find_project_root, find_projects};
pub use doctor::{Check, CheckLevel};
pub use error::EngineError;
pub use inventory::{Installed, Inventory, TargetState, TargetStatus, Unmanaged};
pub use lockfile::{LockEntry, Lockfile};
pub use manifest::{Drift, Manifest};
pub use ops::{Fetched, Selection, UpdateCheck, UpdateState};
pub use plan::{Action, FileChanges, Plan, PlanItem, Problem, ProblemKind, TargetPlan};
pub use policy::{Policies, Violation};
pub use resolve::{Reason, Requirement};
pub use stack::{Technology, technologies};
pub use suggest::Suggestion;
pub use transaction::{HistoryItem, HistoryRecord};

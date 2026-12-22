//! What goes together: skills and MCP servers, popular skills, and skills that
//! other tools installed.

use crate::desk::{Answer, Desk, say};
use crate::view::{Adopted, Companion, Popular, PopularSkill, Relation};
use prowess_engine::{Action, Plan, ScopeContext, ServerPlan, StepKind, Why};
use std::collections::BTreeSet;

fn reason(why: Why) -> &'static str {
    match why {
        Why::Inside => "inside",
        Why::SameName => "same-name",
        Why::Calls => "calls",
    }
}

impl Desk {
    pub fn relations(&self) -> Answer<Vec<Relation>> {
        let found = self.engine.relations(&self.context()?).map_err(say)?;
        let shown = found.into_iter().map(|relation| Relation {
            why: reason(relation.why).into(),
            skill: relation.skill,
            server: relation.server,
            missing: relation.missing,
        });
        Ok(shown.collect())
    }

    pub(crate) fn servers_with(
        &self,
        context: &ScopeContext,
        plan: &Plan,
    ) -> Answer<Vec<Companion>> {
        if let Some(change) = plan.undoes() {
            let records = self.engine.servers_of(context, change).map_err(say)?;
            let back = records.into_iter().map(|record| Companion {
                name: record.name,
                why: "It was removed together with them".into(),
                chosen: true,
                agents: record.agents,
            });
            return Ok(back.collect());
        }
        let removed = plan.items.iter().filter(|i| i.action == Action::Remove);
        let removed: BTreeSet<_> = removed.map(|item| item.name.as_str()).collect();
        if removed.is_empty() {
            return Ok(Vec::new());
        }
        let found = self.engine.servers_with(context, &removed).map_err(say)?;
        let companion = |found: prowess_engine::Companion| {
            let prowess_engine::Relation {
                skill, server, why, ..
            } = found.relation;
            let reason = match why {
                Why::Inside => format!("It is a program inside {skill}"),
                Why::SameName => format!("It has the same name as {skill}"),
                Why::Calls => format!("{skill} tells agents to use it"),
            };
            let stay = found.needed_by.join(", ");
            Companion {
                name: server,
                chosen: why != Why::Calls && stay.is_empty(),
                why: if stay.is_empty() {
                    reason
                } else {
                    format!("{reason}. {stay} would still need it")
                },
                agents: found.agents,
            }
        };
        Ok(found.into_iter().map(companion).collect())
    }

    pub(crate) fn skills_with(
        &self,
        context: &ScopeContext,
        plan: &ServerPlan,
    ) -> Answer<Vec<Companion>> {
        let goes = plan.steps.iter().all(|step| step.kind == StepKind::Remove);
        // By file, because some agents share one.
        let copies = self.engine.servers(context).servers;
        let mut copies = copies.iter().filter(|copy| copy.entry.name == plan.name);
        let everywhere = copies.all(|copy| plan.steps.iter().any(|step| step.path == copy.path));
        if !goes || plan.is_empty() || !everywhere {
            return Ok(Vec::new());
        }
        let relations = self.engine.relations(context).map_err(say)?;
        let own = |relation: &&prowess_engine::Relation| relation.server == plan.name;
        let found = relations.iter().filter(own).map(|relation| Companion {
            name: relation.skill.clone(),
            chosen: relation.why != Why::Calls,
            why: match relation.why {
                Why::Inside => "The server is a program inside it",
                Why::SameName => "It has the same name",
                Why::Calls => "It tells agents to use this server",
            }
            .into(),
            agents: Vec::new(),
        });
        Ok(found.collect())
    }

    pub fn popular(&self) -> Answer<Popular> {
        let list = self.engine.popular().map_err(say)?;
        let skills = list.skills.into_iter().map(|skill| PopularSkill {
            name: skill.name,
            description: skill.description,
            source: skill.source,
            path: skill.path,
            installs: skill.installs,
            official: skill.official,
            danger: skill.danger,
        });
        Ok(Popular {
            made: list.made,
            skills: skills.collect(),
        })
    }

    /// Takes over the skills whose source is certain. No file of theirs changes.
    pub fn adopt_exact(&self) -> Answer<Adopted> {
        let context = self.context()?;
        let _changing = self.no_changes();
        let done = self.engine.adopt_exact(&context).map_err(say)?;
        Ok(Adopted {
            taken: done.taken,
            left: done.left,
        })
    }
}

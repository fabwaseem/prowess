// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! All the skills there are: sorted into groups, searched and handed out in
//! parts. The list has tens of thousands, too many to send to the window.

use crate::desk::{Answer, Desk, RESULTS, say};
use crate::topics::{group_of, tally};
use crate::view::{Order, Query, Shelf, ShelfSkill};
use prowess_engine::{Grain, Popular, PopularSkill, momentum};
use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

const PART: usize = 60;
/// Shorter words would find almost everything in the user's own sources.
const LEAST: usize = 2;
/// The engine decides whether there is a newer list.
const FRESH: Duration = Duration::from_secs(60 * 60);

struct Item {
    skill: ShelfSkill,
    group: &'static str,
    name: String,
    /// Everything that is searched, in lower case.
    text: String,
}

impl Item {
    fn new(skill: ShelfSkill) -> Self {
        let name = skill.name.to_lowercase();
        let description = skill.description.to_lowercase();
        Self {
            group: group_of(&name, &description),
            text: format!("{name} {} {description}", skill.source.to_lowercase()),
            name,
            skill,
        }
    }

    fn momentum(&self) -> Option<u64> {
        momentum(self.skill.week, self.skill.installs, Grain::Installs)
    }

    fn is_serious(&self) -> bool {
        matches!(self.skill.danger.as_deref(), Some("critical" | "high"))
    }

    fn key(&self) -> (&str, &str) {
        let ShelfSkill {
            source, path, name, ..
        } = &self.skill;
        (source, if path.is_empty() { name } else { path })
    }
}

pub(crate) struct Shelves {
    made: String,
    /// Not only the most installed, and not from yesterday.
    whole: bool,
    since: Instant,
    /// The most installed first.
    items: Vec<Item>,
}

impl Shelves {
    fn new(list: Popular, whole: bool) -> Self {
        let item = |skill: PopularSkill| {
            Item::new(ShelfSkill {
                name: skill.name,
                description: skill.description,
                source: skill.source,
                path: skill.path,
                installs: Some(skill.installs),
                week: skill.week,
                official: skill.official,
                danger: skill.danger,
            })
        };
        Self {
            made: list.made,
            whole,
            since: Instant::now(),
            items: list.skills.into_iter().map(item).collect(),
        }
    }

    /// `own` are from the user's own sources and fit the words already.
    fn find(&self, query: &Query, own: Vec<Item>) -> Shelf {
        let words = query.words.trim().to_lowercase();
        let parts: Vec<&str> = words.split_whitespace().collect();
        let without: HashSet<&str> = query.without.iter().map(String::as_str).collect();
        let fits = |item: &&Item| {
            (!query.official || item.skill.official)
                && (!query.calm || !item.is_serious())
                && !without.contains(item.skill.name.as_str())
                && (query.order != Order::Trending || item.momentum().is_some())
        };
        let has_words = |item: &&Item| parts.iter().all(|part| item.text.contains(part));
        let mut found: Vec<&Item> = self.items.iter().filter(fits).filter(has_words).collect();
        if !own.is_empty() {
            let known: HashSet<_> = self.items.iter().map(Item::key).collect();
            found.extend(
                own.iter()
                    .filter(fits)
                    .filter(|i| !known.contains(&i.key())),
            );
        }

        let in_all_groups = found.len();
        let groups = tally(found.iter().map(|item| item.group));
        if let Some(group) = &query.group {
            found.retain(|item| item.group == group);
        }
        let installs = |item: &Item| item.skill.installs;
        // Sorting keeps the order of equals: the most installed first.
        found.sort_by_key(|item| Reverse(installs(item)));
        match query.order {
            Order::Installs => {}
            Order::Trending => found.sort_by_key(|item| Reverse(item.momentum())),
            Order::Fewest => found.sort_by_key(|item| installs(item).unwrap_or(u64::MAX)),
            Order::Name => found.sort_by(|a, b| a.name.cmp(&b.name)),
            Order::Source => found.sort_by(|a, b| a.skill.source.cmp(&b.skill.source)),
        }
        if !words.is_empty() {
            // Who types a name wants that skill first, and then its relatives.
            found.sort_by_key(|item| match &item.name {
                name if *name == words => 0,
                name if parts.iter().all(|part| name.contains(part)) => 1,
                _ => 2,
            });
        }
        let part = found.iter().skip(query.from).take(PART);
        Shelf {
            made: self.made.clone(),
            whole: self.whole,
            trending: self.items.iter().any(|item| item.skill.week.is_some()),
            all: self.items.len(),
            fitting: found.len(),
            groups,
            in_all_groups,
            skills: part.map(|item| item.skill.clone()).collect(),
        }
    }
}

impl Desk {
    fn shelves(&self) -> Answer<Arc<Shelves>> {
        let known = self.state().shelves.clone();
        if let Some(known) = known {
            return Ok(known);
        }
        let list = self.engine.popular_at_once().map_err(say)?;
        let shelves = Arc::new(Shelves::new(list, false));
        // The whole list may have come meanwhile.
        let mut state = self.state();
        Ok(state.shelves.get_or_insert(shelves).clone())
    }

    /// Fetches the newest list with every skill, which can take minutes.
    pub fn whole_list(&self) -> Answer<()> {
        let _one_at_a_time = self
            .fetching
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let known = self.state().shelves.clone();
        if known.is_some_and(|known| known.whole && known.since.elapsed() < FRESH) {
            return Ok(());
        }
        let list = self.engine.popular().map_err(say)?;
        self.state().shelves = Some(Arc::new(Shelves::new(list, true)));
        Ok(())
    }

    pub fn discover(&self, query: &Query) -> Answer<Shelf> {
        let words = query.words.trim();
        let mut own = Vec::new();
        if words.len() >= LEAST {
            let hits = self.catalog()?.search(words, RESULTS).map_err(say)?;
            own.extend(hits.into_iter().map(|hit| {
                Item::new(ShelfSkill {
                    name: hit.name,
                    description: hit.description,
                    source: hit.source,
                    path: hit.path,
                    installs: None,
                    week: None,
                    official: false,
                    danger: None,
                })
            }));
        }
        Ok(self.shelves()?.find(query, own))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str, installs: u64, danger: Option<&str>) -> PopularSkill {
        PopularSkill {
            name: name.into(),
            description: format!("About {name}."),
            source: "github:o/r".into(),
            path: format!("skills/{name}"),
            installs,
            week: None,
            official: installs > 1000,
            danger: danger.map(String::from),
        }
    }

    fn list(skills: Vec<PopularSkill>) -> Shelves {
        let made = "2026-12-23".into();
        Shelves::new(Popular { made, skills }, true)
    }

    fn shelves() -> Shelves {
        let skills = vec![
            skill("sql-helper", 5000, None),
            skill("css-tricks", 900, Some("high")),
            skill("modern-css", 800, None),
            skill("css", 7, None),
            skill("zebra", 1, None),
        ];
        list(skills)
    }

    fn names(shelf: &Shelf) -> Vec<&str> {
        shelf
            .skills
            .iter()
            .map(|skill| skill.name.as_str())
            .collect()
    }

    #[test]
    fn filters_sorts_and_counts() {
        let shelves = shelves();
        let all = shelves.find(&Query::default(), Vec::new());
        assert_eq!(
            names(&all),
            ["sql-helper", "css-tricks", "modern-css", "css", "zebra"]
        );
        assert_eq!(
            all.groups,
            [
                ("Data".into(), 1),
                ("Design".into(), 3),
                ("Other".into(), 1)
            ]
        );

        let query = Query {
            group: Some("Design".into()),
            calm: true,
            order: Order::Name,
            without: vec!["zebra".into()],
            ..Query::default()
        };
        let found = shelves.find(&query, Vec::new());
        assert_eq!(names(&found), ["css", "modern-css"]);
        assert_eq!((found.all, found.in_all_groups, found.fitting), (5, 3, 2));
        let official = Query {
            official: true,
            ..Query::default()
        };
        assert_eq!(names(&shelves.find(&official, Vec::new())), ["sql-helper"]);
    }

    #[test]
    fn trending_has_only_what_has_grown() {
        assert!(!shelves().find(&Query::default(), Vec::new()).trending);
        let grown = |name: &str, installs, week| PopularSkill {
            week: Some(week),
            ..skill(name, installs, None)
        };
        let shelves = list(vec![
            grown("giant", 4_900_000, 88_000),
            skill("unknown", 9_000, None),
            grown("rising", 220_000, 49_000),
            grown("tiny", 9, 9),
        ]);
        let query = Query {
            order: Order::Trending,
            ..Query::default()
        };
        let found = shelves.find(&query, Vec::new());
        assert_eq!(names(&found), ["rising", "giant", "tiny"]);
        assert!(found.trending && found.fitting == 3 && found.in_all_groups == 3);
    }

    #[test]
    fn the_very_name_comes_first_and_own_sources_are_searched() {
        let own = |name: &str, path: &str| {
            Item::new(ShelfSkill {
                name: name.into(),
                description: "Mine, for CSS.".into(),
                source: "github:o/r".into(),
                path: path.into(),
                installs: None,
                week: None,
                official: false,
                danger: None,
            })
        };
        let query = Query {
            words: " CSS ".into(),
            ..Query::default()
        };
        let own = vec![own("css", "skills/css"), own("my-own", "own")];
        let found = shelves().find(&query, own);
        assert_eq!(names(&found), ["css", "css-tricks", "modern-css", "my-own"]);
    }

    #[test]
    fn parts_follow_each_other_without_gaps() {
        let skills = (0..150)
            .map(|i| skill(&format!("s{i:03}"), 9, None))
            .collect();
        let shelves = list(skills);
        let mut seen = Vec::new();
        loop {
            let query = Query {
                from: seen.len(),
                ..Query::default()
            };
            let part = shelves.find(&query, Vec::new());
            assert_eq!(part.fitting, 150);
            if part.skills.is_empty() {
                break;
            }
            seen.extend(part.skills.into_iter().map(|skill| skill.name));
        }
        assert_eq!(
            seen,
            (0..150).map(|i| format!("s{i:03}")).collect::<Vec<_>>()
        );
    }
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What a skill, server or plugin is about, judged by its words.

use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

const OTHER: &str = "Other";

/// The same table gives the skills their icons.
#[derive(Deserialize)]
struct Topic {
    words: String,
    group: String,
}

static TOPICS: LazyLock<Vec<Topic>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/topics.json"))
        .expect("the table is part of the app")
});

/// The group of each word, and which word counts more.
static WORDS: LazyLock<HashMap<&str, (usize, &str)>> = LazyLock::new(|| {
    let topics = TOPICS.iter().enumerate();
    let words = topics.flat_map(|(rank, topic)| {
        let words = topic.words.split(' ');
        words.map(move |word| (word, (rank, topic.group.as_str())))
    });
    words.collect()
});

fn known_words(text: &str) -> impl Iterator<Item = (usize, &'static str)> {
    let words = text.split(|c: char| !c.is_ascii_alphanumeric());
    words.filter_map(|word| WORDS.get(word).copied())
}

/// By its name, or else by the first telling word of its description. Both
/// are in lower case.
pub(crate) fn group_of(name: &str, description: &str) -> &'static str {
    let by_name = known_words(name).min();
    let found = by_name.or_else(|| known_words(description).next());
    found.map_or(OTHER, |(_, group)| group)
}

/// How many there are of each group.
pub(crate) fn tally(groups: impl Iterator<Item = &'static str>) -> Vec<(String, usize)> {
    let mut sizes: BTreeMap<&str, usize> = BTreeMap::new();
    for group in groups {
        *sizes.entry(group).or_default() += 1;
    }
    let sizes = sizes.into_iter();
    sizes.map(|(group, size)| (group.into(), size)).collect()
}

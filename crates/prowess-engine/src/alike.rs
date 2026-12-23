// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Skills that are described almost alike. An agent chooses by the
//! description, so it may start the wrong one.

use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

/// Found by looking at 155 skills: above it are pairs for the same purpose,
/// far below it pairs that only share a subject.
const ALIKE: f64 = 0.5;
/// With fewer words, two descriptions are alike by chance.
const LEAST: usize = 5;

/// They are in most descriptions and say nothing about the purpose.
const FILLERS: &str = "a an and any are as at be by can do does for from has have if in into is it \
    its not of on one or that the their them they this to use used user using want wants was when \
    whenever will with you your ask asks skill also such more than which who what how all etc about \
    even no only other these those should would could including include trigger triggers claude agent \
    request requests task mention mentions";

fn words(text: &str) -> BTreeSet<String> {
    static WORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]{2,}").expect("valid pattern"));
    let text = text.to_lowercase();
    let words = WORD.find_iter(&text).map(|word| word.as_str());
    let words = words.filter(|word| !FILLERS.split_whitespace().any(|filler| filler == *word));
    words
        .map(|word| {
            let ends = ["ing", "es", "ed", "s"];
            let stem = ends.iter().find_map(|end| word.strip_suffix(end));
            let stem = stem.filter(|stem| stem.chars().count() > 3);
            stem.unwrap_or(word).to_string()
        })
        .collect()
}

/// Pairs of places in `all`, which holds names and descriptions.
pub(crate) fn alike(all: &[(String, String)]) -> Vec<(usize, usize)> {
    let sets: Vec<_> = all
        .iter()
        .map(|(_, description)| words(description))
        .collect();
    let mut known: BTreeMap<&str, f64> = BTreeMap::new();
    for word in sets.iter().flatten() {
        *known.entry(word).or_default() += 1.0;
    }
    // A word that many have says little. Among few skills, that cannot be told.
    let many = sets.len().max(100) as f64;
    let weight = |word: &String| (1.0 + many / known[word.as_str()]).ln().powi(2);
    let sizes: Vec<f64> = sets
        .iter()
        .map(|set| set.iter().map(weight).sum::<f64>().sqrt())
        .collect();
    let mut found = Vec::new();
    for (second, other) in sets.iter().enumerate() {
        for (first, set) in sets[..second].iter().enumerate() {
            if set.len() < LEAST || other.len() < LEAST {
                continue;
            }
            let shared: f64 = set.intersection(other).map(weight).sum();
            if shared / (sizes[first] * sizes[second]) >= ALIKE {
                found.push((first, second));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_descriptions_for_the_same_purpose() {
        let all = [
            (
                "entry",
                "Prepare journal entries with debits, credits and supporting detail for the month end close.",
            ),
            (
                "entry-prep",
                "Prepare journal entries with proper debits and credits. Use when booking accruals at month end.",
            ),
            (
                "docx",
                "Create, read and edit Word documents, with headings, tables and page numbers.",
            ),
            (
                "pptx",
                "Create, read and edit slide decks, with speaker notes and layouts.",
            ),
            ("short", "Journal entries"),
            ("short-too", "Journal entries"),
        ];
        let all = all.map(|(name, text)| (name.to_string(), text.to_string()));
        assert_eq!(alike(&all), [(0, 1)]);
    }
}

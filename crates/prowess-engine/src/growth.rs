// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What is trending: what has grown the most for its size in seven days. The
//! numbers of a week alone would only show the largest again.

/// Added to the size of everything, so that doubling from nine to eighteen does
/// not count as much as doubling from many thousands.
#[derive(Debug, Clone, Copy)]
pub enum Grain {
    Installs = 10_000,
    Stars = 1_000,
}

/// To sort by. `None` if it has not grown, or nobody knows.
pub fn momentum(week: Option<u64>, total: Option<u64>, grain: Grain) -> Option<u64> {
    let week = week.filter(|week| *week > 0)?;
    let before = total?.saturating_sub(week);
    Some(week.saturating_mul(1_000_000) / before.saturating_add(grain as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_counts_by_size_but_not_for_a_handful() {
        let of = |week, total| momentum(Some(week), Some(total), Grain::Installs);
        assert!(of(5_000, 5_000) > of(88_000, 4_900_000), "new and wanted");
        assert!(of(49_000, 220_000) > of(500, 1_000), "a few hundred");
        assert!(of(5_000, 5_000) > of(9, 9), "nine people");
        assert_eq!(of(0, 10), None);
        assert_eq!(momentum(None, Some(10), Grain::Stars), None);
    }
}

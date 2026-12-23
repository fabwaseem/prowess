// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Lists that are the same for everybody, fetched once a day.

use crate::context::Engine;
use crate::fsx::write_atomic;
use prowess_source::Http;
use std::fs;
use std::path::Path;
use std::time::Duration;

const FRESH: Duration = Duration::from_secs(20 * 60 * 60);
/// For the largest list on a slow line. Without any line it fails at once.
const WAIT: Duration = Duration::from_secs(15 * 60);

/// What was fetched last, however old it is.
pub(crate) fn copy_of<T>(
    copy: &Path,
    understand: impl Fn(&[u8]) -> Result<T, String>,
) -> Option<T> {
    understand(&fs::read(copy).ok()?).ok()
}

impl Engine {
    /// The list from today, or an older copy if there is no connection.
    pub(crate) fn newest<T>(
        &self,
        address: &str,
        copy: &Path,
        largest: u64,
        understand: impl Fn(&[u8]) -> Result<T, String>,
    ) -> Result<T, String> {
        let known = || copy_of(copy, &understand);
        let age = fs::metadata(copy).and_then(|meta| meta.modified());
        if age.is_ok_and(|time| time.elapsed().is_ok_and(|age| age < FRESH))
            && let Some(known) = known()
        {
            return Ok(known);
        }
        let http = Http::new(address.starts_with("http://127.0.0.1:"), WAIT);
        let found = http
            .get(address, largest)
            .and_then(|text| understand(&text).map(|list| (text, list)));
        match found {
            Ok((text, list)) => {
                // Without the copy it is only fetched again.
                if copy
                    .parent()
                    .is_some_and(|dir| fs::create_dir_all(dir).is_ok())
                {
                    drop(write_atomic(copy, &text));
                }
                Ok(list)
            }
            Err(error) => known().ok_or(error),
        }
    }
}

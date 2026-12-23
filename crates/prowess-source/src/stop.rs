// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Lets a person stop a download that takes too long.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

const IDLE: u8 = 0;
const RUNNING: u8 = 1;
const STOPPED: u8 = 2;

/// Shared by whoever downloads and whoever may stop it.
#[derive(Debug, Clone, Default)]
pub struct Stop(Arc<AtomicU8>);

impl Stop {
    /// Does something that may be stopped. `None` if it was, whatever came
    /// of it. Only for one thing at a time.
    pub fn watch<T>(&self, work: impl FnOnce() -> T) -> Option<T> {
        self.0.store(RUNNING, Ordering::SeqCst);
        let done = work();
        (self.0.swap(IDLE, Ordering::SeqCst) != STOPPED).then_some(done)
    }

    /// False if there is nothing to stop. It does not affect what comes later.
    pub fn stop(&self) -> bool {
        let order = Ordering::SeqCst;
        self.0
            .compare_exchange(RUNNING, STOPPED, order, order)
            .is_ok()
    }

    pub(crate) fn is_stopped(&self) -> bool {
        self.0.load(Ordering::SeqCst) == STOPPED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_running_is_stopped() {
        let stop = Stop::default();
        assert!(!stop.stop());
        assert_eq!(stop.watch(|| 1), Some(1));
        let other = stop.clone();
        assert_eq!(stop.watch(|| assert!(other.stop())), None);
        assert!(!stop.is_stopped());
        assert_eq!(stop.watch(|| 2), Some(2));
    }
}

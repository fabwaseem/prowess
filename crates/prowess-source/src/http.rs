// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Fetching small files from websites.

use std::time::Duration;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

const MAX_REDIRECTS: u32 = 5;

#[derive(Debug, Clone)]
pub struct Http {
    agent: Agent,
}

impl Http {
    /// Without encryption only if `local`.
    pub fn new(local: bool, timeout: Duration) -> Self {
        let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier);
        let agent = Agent::config_builder()
            .https_only(!local)
            .timeout_global(Some(timeout))
            .max_redirects(MAX_REDIRECTS)
            .user_agent(concat!("prowess/", env!("CARGO_PKG_VERSION")))
            .tls_config(tls.build())
            .build()
            .into();
        Self { agent }
    }

    /// The body of the answer, which may have at most `limit` bytes.
    pub fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>, String> {
        let result = self.agent.get(url).call().and_then(|mut response| {
            let body = response.body_mut().with_config().limit(limit);
            body.read_to_vec()
        });
        result.map_err(|error| format!("could not get {url}: {error}"))
    }
}

/// Only names that cannot leave this computer may do without encryption.
pub fn is_loopback(host: &str) -> bool {
    let name = host.split(':').next().unwrap_or(host);
    name == "localhost" || name == "127.0.0.1"
}

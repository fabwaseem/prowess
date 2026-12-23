// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Fetching small files from websites.

use crate::Stop;
use std::io::Read;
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

impl Http {
    /// Like `get`, for something that a person may stop while it arrives.
    pub(crate) fn get_until(
        &self,
        url: &str,
        limit: u64,
        stop: Option<&Stop>,
    ) -> Result<Option<Vec<u8>>, String> {
        let failed = |error: ureq::Error| format!("could not get {url}: {error}");
        let response = self.agent.get(url).call().map_err(failed)?;
        let body = response.into_body().into_with_config().limit(limit);
        let mut body = body.reader();
        let mut bytes = Vec::new();
        let mut part = vec![0; 64 * 1024];
        loop {
            if stop.is_some_and(Stop::is_stopped) {
                return Ok(None);
            }
            match body.read(&mut part) {
                Ok(0) => return Ok(Some(bytes)),
                Ok(read) => bytes.extend_from_slice(&part[..read]),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(error) => return Err(format!("could not get {url}: {error}")),
            }
        }
    }
}

/// What a website answered, whatever its status. The body has not been read.
pub struct Reply {
    pub status: u16,
    /// Names are in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Box<dyn Read>,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut headers = self.headers.iter();
        headers
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

#[derive(Debug)]
pub enum PostError {
    Slow,
    Failed(String),
}

impl Http {
    /// Sends JSON. It does not follow redirects, which could take what is in
    /// the headers to someone else.
    pub fn post(
        &self,
        url: &str,
        headers: &[(String, String)],
        body: &[u8],
        timeout: Duration,
    ) -> Result<Reply, PostError> {
        let config = self.agent.post(url).config();
        let mut request = config
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build();
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let reply = request.send(body).map_err(|error| match error {
            ureq::Error::Timeout(_) => PostError::Slow,
            error => PostError::Failed(error.to_string()),
        })?;
        let text = |value: &ureq::http::HeaderValue| value.to_str().map(String::from).ok();
        let named = |(name, value): (&ureq::http::HeaderName, _)| {
            Some((name.as_str().to_string(), text(value)?))
        };
        Ok(Reply {
            status: reply.status().as_u16(),
            headers: reply.headers().iter().filter_map(named).collect(),
            body: Box::new(reply.into_body().into_reader()),
        })
    }
}

/// Only names that cannot leave this computer may do without encryption.
pub fn is_loopback(host: &str) -> bool {
    let name = host.split(':').next().unwrap_or(host);
    name == "localhost" || name == "127.0.0.1"
}

// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The other side of `web`: what a website has to serve so that its skills can
//! be installed. The same input always gives the same bytes.

use crate::web::SCHEMA;
use flate2::Compression;
use flate2::write::GzEncoder;
use prowess_core::{FileSet, sha256_hex};
use serde_json::json;
use std::io;
use tar::{Builder, Header};

/// Where the index and the archives belong, below the root of the website.
pub const PUBLISH_FOLDER: &str = ".well-known/agent-skills";

/// One skill, ready to be served as `<name>.tar.gz` next to the index.
#[derive(Debug)]
pub struct Archive {
    pub name: String,
    pub description: String,
    pub bytes: Vec<u8>,
}

impl Archive {
    pub fn new(name: &str, description: &str, files: &FileSet) -> io::Result<Self> {
        let mut builder = Builder::new(GzEncoder::new(Vec::new(), Compression::best()));
        for (path, file) in files.iter() {
            let mut header = Header::new_gnu();
            header.set_size(file.bytes.len() as u64);
            header.set_mode(if file.executable { 0o755 } else { 0o644 });
            header.set_mtime(0);
            builder.append_data(&mut header, path, file.bytes.as_slice())?;
        }
        Ok(Self {
            name: name.into(),
            description: description.into(),
            bytes: builder.into_inner()?.finish()?,
        })
    }

    pub fn file_name(&self) -> String {
        format!("{}.tar.gz", self.name)
    }

    pub fn digest(&self) -> String {
        format!("sha256:{}", sha256_hex(&self.bytes))
    }
}

pub fn index(archives: &[Archive]) -> String {
    let skills: Vec<_> = archives
        .iter()
        .map(|archive| {
            json!({
                "name": archive.name,
                "type": "archive",
                "description": archive.description,
                "url": archive.file_name(),
                "digest": archive.digest(),
            })
        })
        .collect();
    format!("{:#}\n", json!({ "$schema": SCHEMA, "skills": skills }))
}

/// Whether this text is such an index, in the version we write.
pub fn is_index(bytes: &[u8]) -> bool {
    crate::web::read_index(bytes).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_core::Limits;

    #[test]
    fn what_is_packed_can_be_read_again() {
        let limits = Limits::default();
        let long = format!("{}/x.txt", "deep".repeat(40));
        let mut files = FileSet::new();
        for (path, run) in [
            ("SKILL.md", false),
            ("run.sh", true),
            (long.as_str(), false),
        ] {
            files.insert(path, path.into(), run, &limits).unwrap();
        }
        let pack = || Archive::new("a", "Does it.", &files).unwrap();
        assert_eq!(pack().bytes, pack().bytes);
        let back = crate::archive::unpack(&pack().bytes, &limits).unwrap();
        assert_eq!(back.checksum(), files.checksum());
        assert!(back.get("run.sh").unwrap().executable);
        assert!(is_index(index(&[pack()]).as_bytes()));
        assert!(!is_index(b"{}"));
    }
}

//! Skills published by a website, following the Agent Skills discovery draft,
//! version 0.2.0: an index at a fixed address names one file or archive per
//! skill, with its SHA-256.
//!
//! The checksum shows that a file is the one the index means. It does not
//! show who wrote it: whoever controls the website controls both.

use crate::SourceError;
use flate2::read::GzDecoder;
use prowess_core::{
    FileSet, FileSetError, Limits, SKILL_FILE, Skill, is_ignored_component, is_valid_name,
    sha256_hex,
};
use serde::Deserialize;
use std::io::{Cursor, Read};
use std::time::Duration;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

const INDEX: &str = "/.well-known/agent-skills/index.json";
pub(crate) const SCHEMA: &str = "https://schemas.agentskills.io/discovery/0.2.0/schema.json";
const MAX_INDEX_BYTES: u64 = 5 * 1024 * 1024;
const MAX_SKILLS: usize = 5_000;
const TIMEOUT: Duration = Duration::from_secs(120);
const MAX_REDIRECTS: u32 = 5;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct Entry {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    digest: String,
}

#[derive(Deserialize)]
struct Index {
    #[serde(rename = "$schema")]
    schema: Option<String>,
    skills: Vec<Entry>,
}

/// One website's index, as it was when opened.
#[derive(Debug)]
pub(crate) struct Site {
    agent: Agent,
    /// Such as `https://example.com`.
    base: String,
    pub entries: Vec<Entry>,
}

/// Only names that cannot leave this computer may do without encryption.
pub(crate) fn is_loopback(host: &str) -> bool {
    let name = host.split(':').next().unwrap_or(host);
    name == "localhost" || name == "127.0.0.1"
}

pub(crate) fn check_host(host: &str) -> Result<(), String> {
    let (name, port) = host.split_once(':').unwrap_or((host, "443"));
    let label = |label: &str| {
        let inside = label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        !label.is_empty() && inside && !label.starts_with('-') && !label.ends_with('-')
    };
    let named = name.split('.').all(label) && (name.contains('.') || is_loopback(name));
    if named && port.parse::<u16>().is_ok() {
        Ok(())
    } else {
        Err(format!(
            "`{}` is not the name of a website",
            host.escape_debug()
        ))
    }
}

impl Site {
    pub fn open(host: &str) -> Result<Self, SourceError> {
        let local = is_loopback(host);
        let scheme = if local { "http" } else { "https" };
        let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier);
        let agent = Agent::config_builder()
            .https_only(!local)
            .timeout_global(Some(TIMEOUT))
            .max_redirects(MAX_REDIRECTS)
            .user_agent(concat!("prowess/", env!("CARGO_PKG_VERSION")))
            .tls_config(tls.build())
            .build()
            .into();
        let mut site = Self {
            agent,
            base: format!("{scheme}://{host}"),
            entries: Vec::new(),
        };
        let bytes = site.get(&format!("{}{INDEX}", site.base), MAX_INDEX_BYTES)?;
        site.entries = read_index(&bytes).map_err(|detail| site.error(detail))?;
        Ok(site)
    }

    fn error(&self, detail: String) -> SourceError {
        SourceError::Web {
            site: self.base.clone(),
            detail,
        }
    }

    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>, SourceError> {
        let result = self.agent.get(url).call().and_then(|mut response| {
            let body = response.body_mut().with_config().limit(limit);
            body.read_to_vec()
        });
        result.map_err(|error| self.error(format!("could not get {url}: {error}")))
    }

    /// Downloads one skill, checks it against the index, and unpacks it.
    pub fn load(&self, name: &str, limits: &Limits) -> Result<FileSet, SourceError> {
        let entry = self.entries.iter().find(|entry| entry.name == name);
        let entry = entry.ok_or_else(|| SourceError::NoSkillAt(name.into()))?;
        let url = resolve(&self.base, &entry.url).map_err(|detail| self.error(detail))?;
        let bytes = self.get(&url, limits.max_total_bytes)?;
        if format!("sha256:{}", sha256_hex(&bytes)) != entry.digest {
            let detail = format!("{url} is not the file that the index describes");
            return Err(self.error(detail));
        }
        let files = match entry.kind.as_str() {
            "skill-md" => {
                let mut files = FileSet::new();
                files.insert(SKILL_FILE, bytes, false, limits)?;
                files
            }
            "archive" => unpack(&bytes, limits).map_err(|error| match error {
                Unpack::Files(error) => error.into(),
                Unpack::Archive(detail) => self.error(format!("cannot unpack {url}: {detail}")),
            })?,
            kind => {
                let kind = kind.escape_debug();
                return Err(self.error(format!("`{name}` has the unknown type `{kind}`")));
            }
        };
        let inside = files.get(SKILL_FILE).map(|file| Skill::parse(&file.bytes));
        match inside {
            None => Err(SourceError::NoSkillAt(name.into())),
            // Whoever chose a skill by its name in the index gets that one.
            Some(Ok(skill)) if skill.name != name => {
                let other = skill.name.escape_debug().to_string();
                Err(self.error(format!(
                    "`{name}` turned out to be a skill called `{other}`"
                )))
            }
            Some(_) => Ok(files),
        }
    }
}

pub(crate) fn read_index(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let index: Index = serde_json::from_slice(bytes)
        .map_err(|error| format!("its list of skills cannot be read: {error}"))?;
    match index.schema.as_deref() {
        Some(SCHEMA) => {}
        Some(other) => {
            let other = other.escape_debug();
            return Err(format!(
                "its list of skills has an unknown format, `{other}`"
            ));
        }
        None => {
            return Err("its list of skills has the old format, which has no checksums".into());
        }
    }
    if index.skills.len() > MAX_SKILLS {
        return Err(format!("it lists more than {MAX_SKILLS} skills"));
    }
    let mut entries = index.skills;
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(bad) = entries.iter().find(|entry| !is_valid_name(&entry.name)) {
        let name = bad.name.escape_debug();
        return Err(format!("it lists a skill with the invalid name `{name}`"));
    }
    if let Some(twice) = entries.windows(2).find(|pair| pair[0].name == pair[1].name) {
        return Err(format!("it lists `{}` twice", twice[0].name));
    }
    Ok(entries)
}

/// The address of a file, given relative to the index.
fn resolve(base: &str, url: &str) -> Result<String, String> {
    let bad = |c: char| c.is_whitespace() || c.is_control() || c == '\\' || c == '@';
    if url.is_empty() || url.contains(bad) || url.split('/').any(|part| part == "..") {
        return Err(format!("`{}` is not a usable address", url.escape_debug()));
    }
    if url.starts_with("https://") || url.starts_with(&format!("{base}/")) {
        return Ok(url.into());
    }
    if url.contains("://") || url.starts_with("//") {
        return Err(format!("{url} does not use https"));
    }
    if url.starts_with('/') {
        return Ok(format!("{base}{url}"));
    }
    let folder = INDEX.trim_end_matches("index.json");
    Ok(format!("{base}{folder}{url}"))
}

#[derive(Debug)]
pub(crate) enum Unpack {
    Files(FileSetError),
    Archive(String),
}

impl From<FileSetError> for Unpack {
    fn from(error: FileSetError) -> Self {
        Self::Files(error)
    }
}

/// Unpacks into memory. Nothing in the archive decides where files go: each
/// path passes the same checks as those from git, and links are refused.
pub(crate) fn unpack(bytes: &[u8], limits: &Limits) -> Result<FileSet, Unpack> {
    // The content is more reliable than what a server says about it.
    match bytes {
        [0x1f, 0x8b, ..] => unpack_tar(bytes, limits),
        [b'P', b'K', ..] => unpack_zip(bytes, limits),
        _ => Err(Unpack::Archive("it is neither .tar.gz nor .zip".into())),
    }
}

fn unpack_tar(bytes: &[u8], limits: &Limits) -> Result<FileSet, Unpack> {
    let broken = |error: std::io::Error| Unpack::Archive(error.to_string());
    // Also bounds what is skipped: folders, padding and long headers.
    let most = limits.max_total_bytes + limits.max_files as u64 * 4096;
    let mut archive = tar::Archive::new(GzDecoder::new(bytes).take(most));
    let mut files = FileSet::new();
    for (count, entry) in archive.entries().map_err(broken)?.enumerate() {
        let mut entry = entry.map_err(broken)?;
        check_count(count, limits)?;
        let path = String::from_utf8(entry.path_bytes().into_owned())
            .map_err(|_| Unpack::Archive("a path is not valid UTF-8".into()))?;
        let kind = entry.header().entry_type();
        if kind.is_dir() || kind.is_pax_global_extensions() {
            continue;
        }
        if kind.is_symlink() || kind.is_hard_link() {
            let target = entry.link_name_bytes().unwrap_or_default();
            let target = String::from_utf8_lossy(&target).into_owned();
            return Err(FileSetError::UnsafeLink { path, target }.into());
        }
        if !kind.is_file() {
            return Err(FileSetError::SpecialFile(path).into());
        }
        let executable = entry.header().mode().is_ok_and(|mode| mode & 0o111 != 0);
        add(&mut files, &path, &mut entry, executable, limits)?;
    }
    Ok(files)
}

fn unpack_zip(bytes: &[u8], limits: &Limits) -> Result<FileSet, Unpack> {
    let broken = |error: zip::result::ZipError| Unpack::Archive(error.to_string());
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(broken)?;
    let mut files = FileSet::new();
    for index in 0..archive.len() {
        check_count(index, limits)?;
        let mut entry = archive.by_index(index).map_err(broken)?;
        let path = entry.name().map_err(broken)?.into_owned();
        if entry.is_dir() {
            continue;
        }
        if entry.is_symlink() {
            let target = "another place".into();
            return Err(FileSetError::UnsafeLink { path, target }.into());
        }
        let executable = entry.unix_mode().is_some_and(|mode| mode & 0o111 != 0);
        add(&mut files, &path, &mut entry, executable, limits)?;
    }
    Ok(files)
}

fn check_count(count: usize, limits: &Limits) -> Result<(), FileSetError> {
    // Folders count as well, so leave room for one per file.
    if count >= limits.max_files * 2 {
        return Err(FileSetError::TooManyFiles(limits.max_files));
    }
    Ok(())
}

fn add(
    files: &mut FileSet,
    path: &str,
    content: &mut impl Read,
    executable: bool,
    limits: &Limits,
) -> Result<(), Unpack> {
    let path = path.strip_prefix("./").unwrap_or(path);
    if path.split('/').any(is_ignored_component) {
        return Ok(());
    }
    // The size that the archive claims is not trusted. One byte more than
    // allowed is enough for `insert` to refuse the file.
    let mut bytes = Vec::new();
    content
        .take(limits.max_file_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| Unpack::Archive(error.to_string()))?;
    files.insert(path, bytes, executable, limits)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Write;
    use tar::{Builder, EntryType, Header};

    const LIMITS: Limits = Limits {
        max_files: 5,
        max_file_bytes: 1000,
        max_total_bytes: 2000,
    };

    /// Writes the path straight into the header, because the library refuses
    /// to create the archives an attacker would.
    fn tar(entries: &[(&str, EntryType, &[u8])]) -> Vec<u8> {
        let mut builder = Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
        for (path, kind, content) in entries {
            let mut header = Header::new_ustar();
            header.as_old_mut().name[..path.len()].copy_from_slice(path.as_bytes());
            header.set_entry_type(*kind);
            header.set_size(content.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            builder.append(&header, *content).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap()
    }

    fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, content) in entries {
            let options = zip::write::SimpleFileOptions::default();
            writer.start_file(*path, options).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn both_formats_give_the_same_files() {
        let from_tar = unpack(
            &tar(&[
                ("./", EntryType::Directory, b""),
                ("./SKILL.md", EntryType::Regular, b"hi"),
                ("./.git/config", EntryType::Regular, b"x"),
                ("scripts/run.sh", EntryType::Regular, b"echo"),
            ]),
            &LIMITS,
        )
        .unwrap();
        let from_zip = unpack(
            &zip(&[("SKILL.md", b"hi"), ("scripts/run.sh", b"echo")]),
            &LIMITS,
        )
        .unwrap();
        assert_eq!(from_tar.checksum(), from_zip.checksum());
        assert_eq!(from_tar.iter().count(), 2);
        assert!(from_tar.get("scripts/run.sh").unwrap().executable);
    }

    #[test]
    fn hostile_archives_are_refused() {
        let file = EntryType::Regular;
        let big = vec![b'a'; 1001];
        let half = vec![b'a'; 900];
        let bad: &[(&str, Vec<u8>)] = &[
            ("up", tar(&[("../x", file, b"")])),
            ("absolute", tar(&[("/etc/x", file, b"")])),
            ("drive", tar(&[("C:/x", file, b"")])),
            ("backslash", tar(&[("..\\x", file, b"")])),
            ("link", tar(&[("x", EntryType::Symlink, b"")])),
            ("hard link", tar(&[("x", EntryType::Link, b"")])),
            ("device", tar(&[("x", EntryType::Char, b"")])),
            ("large", tar(&[("x", file, &big)])),
            (
                "total",
                tar(&[("a", file, &half), ("b", file, &half), ("c", file, &half)]),
            ),
            ("case", tar(&[("a", file, b""), ("A", file, b"")])),
            (
                "folders",
                tar(&[("d/", EntryType::Directory, &b""[..]); 20]),
            ),
            ("zip up", zip(&[("../x", b"")])),
            ("zip large", zip(&[("x", &big)])),
            ("cut off", tar(&[("a", file, &half)])[..40].to_vec()),
            ("other", b"hello".to_vec()),
        ];
        for (what, bytes) in bad {
            assert!(unpack(bytes, &LIMITS).is_err(), "{what}");
        }
    }

    #[test]
    fn a_bomb_stops_early() {
        // 20 MB of zeros in a skipped folder entry, 20 kB on the wire.
        let zeros = vec![0; 20_000_000];
        let bomb = tar(&[("d/", EntryType::Directory, &zeros)]);
        assert!(unpack(&bomb, &LIMITS).is_err());
    }

    #[test]
    fn addresses() {
        let at = |url: &str| resolve("https://a.b", url);
        let folder = "https://a.b/.well-known/agent-skills/";
        assert_eq!(at("/x.md").unwrap(), "https://a.b/x.md");
        assert_eq!(at("x/SKILL.md").unwrap(), format!("{folder}x/SKILL.md"));
        assert_eq!(at("https://c.d/x").unwrap(), "https://c.d/x");
        for bad in [
            "",
            "//c.d/x",
            "http://c.d/x",
            "file:///x",
            "../x",
            "https://u@c.d/x",
        ] {
            assert!(at(bad).is_err(), "{bad}");
        }
        for good in ["example.com", "a-b.example.com:8443", "localhost:80"] {
            assert!(check_host(good).is_ok(), "{good}");
        }
        for bad in [
            "", "example", "a..b", "u@a.b", "a.b/c", "a.b:x", "-a.b", "a b.c",
        ] {
            assert!(check_host(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn indexes() {
        let index = |schema: &str, names: &[&str]| {
            let skills: Vec<_> = names
                .iter()
                .map(|name| serde_json::json!({ "name": name, "extra": 1 }))
                .collect();
            let index = serde_json::json!({ "$schema": schema, "skills": skills });
            read_index(index.to_string().as_bytes())
        };
        assert_eq!(index(SCHEMA, &["b", "a"]).unwrap()[0].name, "a");
        for (schema, names) in [
            ("https://x/0.3.0", &["a"][..]),
            (SCHEMA, &["a", "a"]),
            (SCHEMA, &["../a"]),
        ] {
            assert!(index(schema, names).is_err());
        }
        assert!(read_index(b"{\"skills\":[]}").unwrap_err().contains("old"));
        assert!(read_index(b"<html>").is_err());
    }
}

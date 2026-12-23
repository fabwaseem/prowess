// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Archives from a website or from this computer, unpacked into memory.

use flate2::read::GzDecoder;
use prowess_core::{FileSet, FileSetError, Limits, is_ignored_component};
use std::io::{Cursor, Read};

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
        // Some programs for Windows write `\\`, against the rules of the format.
        let path = entry.name().map_err(broken)?.replace('\\', "/");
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
    // What macOS adds to a .zip is about its own file system.
    let extra = path.starts_with("__MACOSX/");
    if extra || path.split('/').any(is_ignored_component) {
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
    fn what_other_systems_add_does_no_harm() {
        let files = zip(&[("s\\SKILL.md", b"hi"), ("__MACOSX/s/._SKILL.md", b"x")]);
        let files = unpack(&files, &LIMITS).unwrap();
        assert_eq!(
            files.iter().map(|(path, _)| path).collect::<Vec<_>>(),
            ["s/SKILL.md"]
        );
        assert!(unpack(&zip(&[("..\\x", b"")]), &LIMITS).is_err());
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
}

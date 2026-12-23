// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Whether terminals find `prowess`. On Windows that is a list of folders in
//! the user's part of the registry. Every other folder in it stays exactly as
//! it is written, also those with a variable such as `%USERPROFILE%`.

use crate::args::PathAction;
use crate::failure::{Failure, Outcome};
use crate::ui::Ui;
use serde_json::json;
use std::io;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_EXPAND_SZ, REG_SZ, RegType};
use winreg::{RegKey, RegValue};

pub fn run(ui: &Ui, action: PathAction) -> Result<Outcome, Failure> {
    let program = std::env::current_exe().map_err(failed)?;
    let folder = program.parent().and_then(|folder| folder.to_str());
    let folder =
        folder.ok_or_else(|| Failure::new("io", "the folder of this program has no plain name"))?;
    let changed = change(folder, action).map_err(failed)?;
    ui.say(if changed {
        "Changed. Terminals notice it when they are opened again."
    } else {
        "Nothing to do."
    });
    Outcome::ok(json!({ "folder": folder, "changed": changed }))
}

fn failed(error: io::Error) -> Failure {
    Failure::new(
        "io",
        format!("could not change where terminals look: {error}"),
    )
}

fn change(folder: &str, action: PathAction) -> io::Result<bool> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let key = user.open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)?;
    let (list, kind) = match key.get_raw_value("Path") {
        Ok(value) => (understand(&value)?, value.vtype),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (String::new(), REG_EXPAND_SZ),
        Err(error) => return Err(error),
    };
    let new = match action {
        PathAction::Add => with(&list, folder),
        PathAction::Remove => without(&list, folder),
    };
    if new == list {
        return Ok(false);
    }
    key.set_raw_value("Path", &written(&new, kind))?;
    Ok(true)
}

/// Fails rather than lose something that is not text.
fn understand(value: &RegValue) -> io::Result<String> {
    let odd = |why: &str| io::Error::new(io::ErrorKind::InvalidData, format!("the list {why}"));
    if value.vtype != REG_SZ && value.vtype != REG_EXPAND_SZ {
        return Err(odd("is not a text"));
    }
    let (units, rest) = value.bytes.as_chunks::<2>();
    if !rest.is_empty() {
        return Err(odd("is damaged"));
    }
    let units: Vec<u16> = units.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    let text = String::from_utf16(&units).map_err(|_| odd("has letters that do not exist"))?;
    Ok(text.trim_end_matches('\0').to_string())
}

fn written(list: &str, vtype: RegType) -> RegValue<'static> {
    let units = list.encode_utf16().chain([0]);
    let bytes: Vec<u8> = units.flat_map(u16::to_le_bytes).collect();
    RegValue {
        bytes: bytes.into(),
        vtype,
    }
}

fn is_same(a: &str, b: &str) -> bool {
    let plain = |path: &str| {
        path.trim()
            .trim_matches('"')
            .trim_end_matches('\\')
            .to_lowercase()
    };
    plain(a) == plain(b)
}

fn with(list: &str, folder: &str) -> String {
    if list.split(';').any(|known| is_same(known, folder)) {
        return list.into();
    }
    // Whether it ends with a mark stays as it is, so that removing the folder
    // gives back exactly what was there.
    match list {
        "" => folder.into(),
        list if list.ends_with(';') => format!("{list}{folder};"),
        list => format!("{list};{folder}"),
    }
}

fn without(list: &str, folder: &str) -> String {
    let others = list.split(';').filter(|known| !is_same(known, folder));
    others.collect::<Vec<_>>().join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r"%USERPROFILE%\bin;C:\Tools\;;C:\Größe";

    #[test]
    fn a_folder_is_added_once_and_leaves_no_trace() {
        let new = with(LIST, r"C:\Apps\Prowess");
        assert_eq!(new, format!(r"{LIST};C:\Apps\Prowess"));
        assert_eq!(with(&new, r"c:\apps\prowess\"), new);
        assert_eq!(without(&new, r"C:\Apps\Prowess"), LIST);
        assert_eq!(without(LIST, r"C:\Apps\Prowess"), LIST);
        assert_eq!(with("", r"C:\P"), r"C:\P");
        assert_eq!(with("a;", "b"), "a;b;");
        assert_eq!(without("a;b;", "b"), "a;");
        assert_eq!(without("b", "b"), "");
    }

    #[test]
    fn the_list_is_read_as_it_was_written() {
        for kind in [REG_SZ, REG_EXPAND_SZ] {
            assert_eq!(understand(&written(LIST, kind)).unwrap(), LIST);
        }
        let odd = RegValue {
            bytes: vec![0x00, 0xd8].into(),
            vtype: REG_SZ,
        };
        assert!(understand(&odd).is_err());
    }
}

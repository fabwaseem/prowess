// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! New versions of Prowess itself. They are downloaded and checked in the
//! background, and installed only when the user says so.
//!
//! A download has to be signed with our key, for exactly the version it is
//! announced as. Only packages can be updated; a copy built from source has no
//! key and never asks.

use crate::desk::Desk;
use crate::view::{AppInfo, NewVersion};
use std::time::Duration;
use tauri::async_runtime::Mutex;
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

const ASK_TIMEOUT: Duration = Duration::from_secs(20);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// The version that is ready to be installed, with its checked installer.
/// Locked while one is being fetched, so that it is fetched once.
#[derive(Default)]
pub struct Ready(Mutex<Option<(Update, Vec<u8>)>>);

fn can_update<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.config().plugins.0.contains_key("updater")
}

/// The updater refuses to start without its settings, which only packages have.
pub fn set_up<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    app.manage(Ready::default());
    if can_update(app) {
        app.plugin(tauri_plugin_updater::Builder::new().build())?;
    }
    Ok(())
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        updates: can_update(&app),
        command: command(),
    }
}

/// Just its name if a terminal finds it, or else the one that came with this
/// app.
fn command() -> Option<String> {
    let name = format!("prowess{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::var_os("PATH").unwrap_or_default();
    if std::env::split_paths(&path).any(|dir| dir.join(&name).is_file()) {
        return Some("prowess".into());
    }
    let beside = std::env::current_exe().ok()?.with_file_name(name);
    beside.is_file().then(|| beside.display().to_string())
}

/// Looks for a new version and downloads it. Nothing if this is the newest.
#[tauri::command]
pub async fn fetch_update(
    app: AppHandle,
    ready: State<'_, Ready>,
) -> Result<Option<NewVersion>, String> {
    if !can_update(&app) {
        return Err("this copy was built from source, so it does not update itself".into());
    }
    let mut ready = ready.0.lock().await;
    let asked = async {
        let builder = app.updater_builder().timeout(ASK_TIMEOUT);
        builder.build()?.check().await
    };
    let mut update = match asked.await {
        Ok(Some(update)) => update,
        Ok(None) => return Ok(None),
        // A release from before there were packages.
        Err(Error::ReleaseNotFound) => return Ok(None),
        Err(error) => return Err(format!("could not look for a new version: {error}")),
    };
    let found = NewVersion {
        version: update.version.clone(),
        notes: update.body.clone().unwrap_or_default(),
    };
    if !matches!(&*ready, Some((known, _)) if known.version == update.version) {
        update.timeout = Some(DOWNLOAD_TIMEOUT);
        let bytes = update.download(|_, _| {}, || {}).await;
        // Also when the signature is wrong. Nothing of it is kept.
        let bytes = bytes
            .map_err(|error| format!("could not download Prowess {}: {error}", found.version))?;
        *ready = Some((update, bytes));
    }
    Ok(Some(found))
}

/// Installs what is ready and starts the new version. Returns only if that
/// did not work.
#[tauri::command]
pub async fn install_update(app: AppHandle, ready: State<'_, Ready>) -> Result<(), String> {
    let ready = ready.0.lock().await;
    let (update, bytes) = ready.as_ref().ok_or("no new version is ready")?;
    let desk = app.state::<Desk>();
    // Not in the middle of changing someone's skills.
    let _still = desk.no_changes();
    update
        .install(bytes)
        .map_err(|error| format!("could not install Prowess {}: {error}", update.version))?;
    app.restart()
}

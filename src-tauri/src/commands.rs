// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The commands the interface calls. `src/backend/backend.js` is the only caller.

use crate::library::{self, Library, Report};
use crate::process;
use crate::profiles::{self, Profile};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tauri::{ipc::Response, Manager, State};

/// The open game. A command clones the `Arc`, so closing the game never waits for a read.
pub type Active = Mutex<Option<Arc<Library>>>;
type Reply<T> = Result<T, String>;

fn failure(error: impl std::fmt::Display) -> String {
    format!("{error:#}")
}

fn set(state: &Active, library: Option<Arc<Library>>) -> Reply<()> {
    *state.lock().map_err(failure)? = library;
    Ok(())
}

/// Runs `work` away from the threads that serve the interface.
async fn task<T: Send + 'static>(work: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Reply<T> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(failure)?.map_err(failure)
}

/// Runs `work` on the open game, as [`task`] does.
async fn with_game<T: Send + 'static>(
    state: State<'_, Active>,
    work: impl FnOnce(&Library) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    let library = state.lock().map_err(failure)?.clone().ok_or("Open a game first.")?;
    task(move || work(&library)).await
}

/// Returns the profile of the sample library.
#[tauri::command]
pub async fn sample(app: tauri::AppHandle) -> Reply<Profile> {
    let dir = app.path().app_local_data_dir().map_err(failure)?.join("Sample");
    task(move || profiles::sample(&dir)).await
}

/// Returns the profiles of the games found on this PC. A drive that does not answer can hold this up for a while.
#[tauri::command]
pub async fn games() -> Reply<Vec<Profile>> {
    task(|| Ok(profiles::detected())).await
}

/// Closes the open game and opens `profile`.
#[tauri::command]
pub async fn mount(state: State<'_, Active>, profile: Profile) -> Reply<Report> {
    set(&state, None)?;
    let (library, report) = task(move || library::open(profile)).await?;
    set(&state, Some(Arc::new(library)))?;
    Ok(report)
}

#[tauri::command]
pub fn close(state: State<Active>) -> Reply<()> {
    set(&state, None)
}

/// Returns a [`Page`](crate::search::Page) of matches.
#[tauri::command]
pub async fn search(
    state: State<'_, Active>,
    query: String,
    packages: bool,
    offset: usize,
    limit: usize,
) -> Reply<Value> {
    with_game(state, move |game| Ok(serde_json::to_value(game.paths.search(&query, packages, offset, limit))?)).await
}

/// Returns a [packet](crate::packet).
#[tauri::command]
pub async fn preview(state: State<'_, Active>, path: String) -> Reply<Response> {
    with_game(state, move |game| {
        process::ensure_closed(&game.process)?;
        game.preview(&path).map(Response::new)
    })
    .await
}

/// Returns a [packet](crate::packet) for each path, each after its length as a little-endian `u32`. The length is 0 for a
/// package that cannot be read.
#[tauri::command]
pub async fn thumbnails(state: State<'_, Active>, paths: Vec<String>) -> Reply<Response> {
    with_game(state, move |game| {
        process::ensure_closed(&game.process)?;
        let mut bytes = Vec::new();
        for path in paths {
            let packet = game.thumbnail(&path).unwrap_or_default();
            bytes.extend_from_slice(&(packet.len() as u32).to_le_bytes());
            bytes.extend(packet);
        }
        Ok(Response::new(bytes))
    })
    .await
}

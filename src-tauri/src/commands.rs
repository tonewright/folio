// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The commands the interface calls. `src/backend/backend.js` is the only caller.
//!
//! A command that returns a [packet](crate::packet) returns bytes, and any other returns JSON.

use crate::catalogue::{Page, Query, Subfolder};
use crate::extract::{self, Jobs, Measured, Options, Pick, Progress, Summary};
use crate::kind::Kind;
use crate::library::{self, File, Library, Report};
use crate::lock::lock;
use crate::packet::joined;
use crate::profiles::{self, Profile};
use crate::views::{About, Columns, Id, Import, Nodes, Parameters, Rows, Viewer};
use anyhow::Context;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{
    ipc::{Channel, Response},
    Manager, State,
};

/// The open game. A command clones the `Arc`, so closing the game never waits for a read.
pub type Active = Mutex<Option<Arc<Viewer>>>;
type Reply<T> = Result<T, String>;
type Game<'a> = State<'a, Active>;

fn failure(error: impl std::fmt::Display) -> String {
    format!("{error:#}")
}

fn opened(game: &Active) -> Reply<Arc<Viewer>> {
    Ok(lock(game).clone().ok_or("Open a game first.")?)
}

/// Runs `work` away from the threads that serve the interface.
async fn task<T: Send + 'static>(work: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Reply<T> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(failure)?.map_err(failure)
}

/// Runs `work` on the open game, as [`task`] does. It reads no archive.
async fn listed<T: Send + 'static>(game: Game<'_>, work: impl FnOnce(&Library) -> T + Send + 'static) -> Reply<T> {
    let viewer = opened(&game)?;
    task(move || Ok(work(&viewer.library))).await
}

/// Runs `work`, which may read the archives of the open game, unless the game itself runs.
async fn read<T: Send + 'static>(
    game: Game<'_>,
    work: impl FnOnce(&Viewer) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    let viewer = opened(&game)?;
    task(move || viewer.library.ensure_closed().and_then(|()| work(&viewer))).await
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
pub async fn mount(game: Game<'_>, profile: Profile) -> Reply<Report> {
    *lock(&game) = None;
    let (library, report) = task(move || library::open(profile)).await?;
    *lock(&game) = Some(Arc::new(Viewer::new(library)));
    Ok(report)
}

#[tauri::command]
pub fn close(game: Game) {
    *lock(&game) = None;
}

/// Returns the folders directly inside `folder`, of one archive or of the game.
#[tauri::command]
pub async fn folders(game: Game<'_>, archive: Option<usize>, folder: String) -> Reply<Vec<Subfolder>> {
    listed(game, move |library| library.subfolders(archive, &folder)).await
}

#[tauri::command]
pub async fn search(game: Game<'_>, query: Query, offset: usize, limit: usize) -> Reply<Page> {
    match query.kind {
        // Finding files of a kind may open packages.
        Some(_) => read(game, move |viewer| viewer.library.search(&query, offset, limit)).await,
        None => listed(game, move |library| library.search(&query, offset, limit)).await?.map_err(failure),
    }
}

/// Returns the place of a file among those that a search finds, or null.
#[tauri::command]
pub async fn place(game: Game<'_>, query: Query, path: String) -> Reply<Option<usize>> {
    listed(game, move |library| library.place(&query, &path)).await?.map_err(failure)
}

/// Returns how many files below a folder are of each kind, or null if there are too many to tell.
#[tauri::command]
pub async fn kinds(game: Game<'_>, query: Query) -> Reply<Option<BTreeMap<Kind, usize>>> {
    read(game, move |viewer| Ok(viewer.library.kinds(&query))).await
}

/// Returns the packet of a thumbnail for each file, [joined].
#[tauri::command]
pub async fn thumbnails(game: Game<'_>, files: Vec<File>) -> Reply<Response> {
    read(game, move |viewer| Ok(Response::new(joined(files.iter().map(|file| viewer.thumbnail(file)))))).await
}

#[tauri::command]
pub async fn about(game: Game<'_>, file: File) -> Reply<About> {
    read(game, move |viewer| viewer.about(&file)).await
}

/// Returns a packet.
#[tauri::command]
pub async fn picture(game: Game<'_>, file: File) -> Reply<Response> {
    read(game, move |viewer| viewer.picture(&file).map(Response::new)).await
}

/// Returns a packet.
#[tauri::command]
pub async fn model(game: Game<'_>, file: File) -> Reply<Response> {
    read(game, move |viewer| viewer.model(&file).map(Response::new)).await
}

#[tauri::command]
pub async fn material(game: Game<'_>, file: File) -> Reply<Parameters> {
    read(game, move |viewer| viewer.material(&file)).await
}

/// Returns a packet.
#[tauri::command]
pub async fn text(game: Game<'_>, file: File) -> Reply<Response> {
    read(game, move |viewer| viewer.text(&file).map(Response::new)).await
}

/// Returns a packet.
#[tauri::command]
pub async fn image(game: Game<'_>, file: File) -> Reply<Response> {
    read(game, move |viewer| viewer.image(&file).map(Response::new)).await
}

#[tauri::command]
pub async fn uses(game: Game<'_>, file: File) -> Reply<Vec<Import>> {
    read(game, move |viewer| viewer.uses(&file)).await
}

#[tauri::command]
pub async fn nodes(
    game: Game<'_>,
    file: File,
    parent: Option<Id>,
    text: String,
    offset: usize,
    limit: usize,
) -> Reply<Nodes> {
    read(game, move |viewer| viewer.nodes(&file, parent, &text, offset, limit)).await
}

#[tauri::command]
pub async fn table(game: Game<'_>, file: File) -> Reply<Columns> {
    read(game, move |viewer| viewer.table(&file)).await
}

#[tauri::command]
pub async fn rows(game: Game<'_>, file: File, text: String, offset: usize, limit: usize) -> Reply<Rows> {
    read(game, move |viewer| viewer.rows(&file, &text, offset, limit)).await
}

/// Returns the bytes themselves.
#[tauri::command]
pub async fn bytes(game: Game<'_>, file: File, part: String, offset: u64, length: u64) -> Reply<Response> {
    read(game, move |viewer| viewer.bytes(&file, &part, offset, length).map(Response::new)).await
}

/// Returns the offset and the length of the first match, or null.
#[tauri::command]
pub async fn find(game: Game<'_>, file: File, part: String, text: String, offset: u64) -> Reply<Option<(u64, usize)>> {
    read(game, move |viewer| viewer.find(&file, &part, &text, offset)).await
}

/// Returns how much `picks` are to extract.
#[tauri::command]
pub async fn measure(game: Game<'_>, picks: Vec<Pick>) -> Reply<Measured> {
    read(game, move |viewer| extract::measure(&viewer.library, &picks)).await
}

/// Extracts `picks` to the folder `to`, and tells `progress` how far it is. Returns once it ends.
#[tauri::command]
pub async fn extract(
    app: tauri::AppHandle,
    game: Game<'_>,
    picks: Vec<Pick>,
    to: PathBuf,
    options: Options,
    progress: Channel<Progress>,
) -> Reply<Summary> {
    read(game, move |viewer| {
        let jobs = app.state::<Jobs>();
        let running = jobs.start().context("Another extraction still runs.")?;
        // A window that has closed takes no progress.
        let tell = move |made| _ = progress.send(made);
        extract::extract(&viewer.library, &picks, &to, options, &running.job, tell)
    })
    .await
}

/// Stops the extraction that runs.
#[tauri::command]
pub fn stop(jobs: State<Jobs>) {
    jobs.stop();
}

/// Shows the folder `to` in Explorer.
#[tauri::command]
pub async fn show(to: PathBuf) -> Reply<()> {
    task(move || extract::show(&to)).await
}

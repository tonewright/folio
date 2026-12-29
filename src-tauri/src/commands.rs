// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The commands the interface calls. `src/backend/backend.js` is the only caller.
//!
//! A command that returns a [packet](crate::packet) returns bytes, and any other returns JSON.

use crate::assets::document::Id;
use crate::assets::material::Parameters;
use crate::assets::Import;
use crate::catalogue::{Page, Query, Subfolder};
use crate::engine::{Preset, PRESETS};
use crate::extract::{self, Jobs, Measured, Options, Pick, Progress, Summary};
use crate::fault::{Failure, Fault};
use crate::kind::Kind;
use crate::library::{self, File, Library, Partners, Report};
use crate::lock::lock;
use crate::log::{self, Level};
use crate::packet::joined;
use crate::plugins::{filetype, Installed, Offer, Store};
use crate::profiles::{self, Profile};
use crate::system;
use crate::views::{About, Columns, Nodes, Rows, Viewer};
use anyhow::Context;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::{
    ipc::{Channel, Response},
    Manager, State,
};

/// The open game. A command clones the `Arc`, so closing the game never waits for a read.
pub type Active = Mutex<Option<Arc<Viewer>>>;
type Reply<T> = Result<T, Failure>;
type Game<'a> = State<'a, Active>;

/// What a command was asked to do, as the log says it if that fails.
struct Act {
    subject: &'static str,
    /// What follows "could not".
    what: &'static str,
    /// The path of the game's file that it is about.
    file: Option<String>,
}

const fn act(subject: &'static str, what: &'static str) -> Act {
    Act { subject, what, file: None }
}

impl Act {
    fn of(self, file: &File) -> Self {
        Self { file: Some(file.path.clone()), ..self }
    }

    fn failed(self, error: impl Into<Failure>) -> Failure {
        let failure = error.into();
        log::failed(Level::Error, self.subject, &format!("could not {}", self.what), self.file.as_deref(), &failure);
        failure
    }
}

/// Runs `work` away from the threads that serve the interface.
async fn task<T: Send + 'static>(act: Act, work: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Reply<T> {
    let done = tauri::async_runtime::spawn_blocking(work).await;
    // The first error is that of a panic.
    done.map_err(anyhow::Error::from).flatten().map_err(|error| act.failed(error))
}

/// Runs `work` on the open game, as [`task`] does. It reads no archive.
async fn listed<T: Send + 'static>(
    act: Act,
    game: Game<'_>,
    work: impl FnOnce(&Library) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    let viewer = lock(&game).clone();
    task(act, move || work(&viewer.context(Fault::NoGame)?.library)).await
}

/// Runs `work`, which may read the archives of the open game, unless the game itself runs.
async fn read<T: Send + 'static>(
    act: Act,
    game: Game<'_>,
    work: impl FnOnce(&Viewer) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    let viewer = lock(&game).clone();
    task(act, move || {
        let viewer = viewer.context(Fault::NoGame)?;
        viewer.library.ensure_closed()?;
        work(&viewer)
    })
    .await
}

/// Returns the profiles of the games found on this PC. A drive that does not answer can hold this up for a while.
#[tauri::command]
pub async fn games() -> Reply<Vec<Profile>> {
    task(act("game", "look for games"), || Ok(profiles::detected())).await
}

/// Returns the ways to open a game that a profile can name.
#[tauri::command]
pub fn presets() -> &'static [Preset] {
    &PRESETS
}

/// Closes the open game and opens `profile`.
#[tauri::command]
pub async fn mount(app: tauri::AppHandle, game: Game<'_>, profile: Profile) -> Reply<Report> {
    *lock(&game) = None;
    let kept = app.path().app_cache_dir().ok();
    let (began, name) = (Instant::now(), profile.name.clone());
    let (library, report) = task(act("game", "open a game"), move || library::open(profile, kept.as_deref())).await?;
    for (name, failure) in report.archives.iter().filter_map(|row| Some((&row.name, row.error.as_ref()?))) {
        log::failed(Level::Warn, "game", "left out an archive", Some(name), failure);
    }
    let (archives, ms) = (report.archives.len(), began.elapsed().as_millis());
    let numbers: [(&str, &dyn Display); 4] =
        [("archives", &archives), ("locked", &report.locked), ("files", &report.files), ("ms", &ms)];
    log::info("game", &format!("opened {name}"), &numbers);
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
    listed(act("list", "list folders"), game, move |library| Ok(library.subfolders(archive, &folder))).await
}

#[tauri::command]
pub async fn search(game: Game<'_>, query: Query, offset: usize, limit: usize) -> Reply<Page> {
    let act = act("list", "list files");
    match query.kind {
        // Finding files of a kind may open them.
        Some(_) => read(act, game, move |viewer| viewer.library.search(&query, offset, limit)).await,
        None => listed(act, game, move |library| library.search(&query, offset, limit)).await,
    }
}

/// Returns the place of a file among those that a search finds, or null.
#[tauri::command]
pub async fn place(game: Game<'_>, query: Query, path: String) -> Reply<Option<usize>> {
    listed(act("list", "find a file's place"), game, move |library| library.place(&query, &path)).await
}

/// Returns how many files below a folder are of each kind, or null if there are too many to tell.
#[tauri::command]
pub async fn kinds(game: Game<'_>, query: Query) -> Reply<Option<BTreeMap<Kind, usize>>> {
    read(act("list", "count the kinds of files"), game, move |viewer| Ok(viewer.library.kinds(&query))).await
}

/// Returns the packet of a thumbnail for each file, [joined].
#[tauri::command]
pub async fn thumbnails(game: Game<'_>, files: Vec<File>) -> Reply<Response> {
    let act = act("list", "show thumbnails");
    read(act, game, move |viewer| Ok(Response::new(joined(files.iter().map(|file| viewer.thumbnail(file)))))).await
}

#[tauri::command]
pub async fn about(game: Game<'_>, file: File) -> Reply<About> {
    let path = file.path.clone();
    let about = read(act("view", "open a file").of(&file), game, move |viewer| viewer.about(&file)).await?;
    if let Some(problem) = &about.problem {
        log::failed(Level::Warn, "view", "shows only the bytes of a file", Some(&path), problem);
    }
    Ok(about)
}

/// Returns a packet with the pixels of a texture, or of one `level` of it.
#[tauri::command]
pub async fn picture(game: Game<'_>, file: File, level: Option<usize>) -> Reply<Response> {
    read(act("view", "show a texture").of(&file), game, move |viewer| viewer.picture(&file, level).map(Response::new))
        .await
}

/// Returns a packet with a level of a texture as the game stores it.
#[tauri::command]
pub async fn level(game: Game<'_>, file: File, level: usize) -> Reply<Response> {
    read(act("view", "read a level of a texture").of(&file), game, move |viewer| {
        viewer.level(&file, level).map(Response::new)
    })
    .await
}

/// Returns a packet.
#[tauri::command]
pub async fn model(game: Game<'_>, file: File) -> Reply<Response> {
    read(act("view", "show a model").of(&file), game, move |viewer| viewer.model(&file).map(Response::new)).await
}

/// Returns a packet with the numbers of a mesh.
#[tauri::command]
pub async fn geometry(game: Game<'_>, file: File) -> Reply<Response> {
    read(act("view", "read the shape of a model").of(&file), game, move |viewer| {
        viewer.geometry(&file).map(Response::new)
    })
    .await
}

/// Returns a packet with the buffers of a model as the game hands them to the graphics card.
#[tauri::command]
pub async fn buffers(game: Game<'_>, file: File) -> Reply<Response> {
    read(act("view", "read the buffers of a model").of(&file), game, move |viewer| {
        viewer.buffers(&file).map(Response::new)
    })
    .await
}

/// Returns the animations that fit a model, or the models that an animation fits.
#[tauri::command]
pub async fn partners(game: Game<'_>, file: File) -> Reply<Partners> {
    read(act("view", "find what an animation fits").of(&file), game, move |viewer| viewer.library.partners(&file)).await
}

/// Returns a packet of some samples of an animation, posed for a model.
#[tauri::command]
pub async fn motion(game: Game<'_>, model: File, animation: File, first: usize, count: usize) -> Reply<Response> {
    let act = act("view", "play an animation").of(&animation);
    read(act, game, move |viewer| viewer.motion(&model, &animation, first, count).map(Response::new)).await
}

#[tauri::command]
pub async fn material(game: Game<'_>, file: File) -> Reply<Parameters> {
    read(act("view", "show a material").of(&file), game, move |viewer| viewer.material(&file)).await
}

/// Returns a packet.
#[tauri::command]
pub async fn text(game: Game<'_>, file: File) -> Reply<Response> {
    read(act("view", "show a text").of(&file), game, move |viewer| viewer.text(&file).map(Response::new)).await
}

/// Returns a packet.
#[tauri::command]
pub async fn image(game: Game<'_>, file: File) -> Reply<Response> {
    read(act("view", "show a picture").of(&file), game, move |viewer| viewer.image(&file).map(Response::new)).await
}

#[tauri::command]
pub async fn uses(game: Game<'_>, file: File) -> Reply<Vec<Import>> {
    read(act("view", "list what a file uses").of(&file), game, move |viewer| viewer.uses(&file)).await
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
    read(act("view", "show properties").of(&file), game, move |viewer| {
        viewer.nodes(&file, parent, &text, offset, limit)
    })
    .await
}

/// Returns the properties of every object of an asset, as the text of a JSON file.
#[tauri::command]
pub async fn properties(game: Game<'_>, file: File) -> Reply<Response> {
    read(act("view", "read properties").of(&file), game, move |viewer| viewer.json(&file).map(Response::new)).await
}

#[tauri::command]
pub async fn table(game: Game<'_>, file: File) -> Reply<Columns> {
    read(act("view", "show a table").of(&file), game, move |viewer| viewer.table(&file)).await
}

#[tauri::command]
pub async fn rows(game: Game<'_>, file: File, text: String, offset: usize, limit: usize) -> Reply<Rows> {
    read(act("view", "show the rows of a table").of(&file), game, move |viewer| {
        viewer.rows(&file, &text, offset, limit)
    })
    .await
}

/// Returns the bytes themselves.
#[tauri::command]
pub async fn bytes(game: Game<'_>, file: File, part: String, offset: u64, length: u64) -> Reply<Response> {
    read(act("view", "show bytes").of(&file), game, move |viewer| {
        viewer.bytes(&file, &part, offset, length).map(Response::new)
    })
    .await
}

/// Returns the offset and the length of the first match, or null.
#[tauri::command]
pub async fn find(game: Game<'_>, file: File, part: String, text: String, offset: u64) -> Reply<Option<(u64, usize)>> {
    read(act("view", "search bytes").of(&file), game, move |viewer| viewer.find(&file, &part, &text, offset)).await
}

/// Returns how much `picks` are to extract.
#[tauri::command]
pub async fn measure(game: Game<'_>, picks: Vec<Pick>) -> Reply<Measured> {
    read(act("extract", "measure what to extract"), game, move |viewer| extract::measure(&viewer.library, &picks)).await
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
    let began = Instant::now();
    let done = read(act("extract", "extract files"), game, move |viewer| {
        let jobs = app.state::<Jobs>();
        let running = jobs.start().context(Fault::ExtractionRuns)?;
        // A window that has closed takes no progress.
        let tell = move |made| _ = progress.send(made);
        extract::extract(&viewer.library, &picks, &to, options, &running.job, tell)
    });
    let summary = done.await?;
    for problem in &summary.listed {
        let text = if problem.original { "saved an original file instead" } else { "left out a file" };
        log::failed(Level::Warn, "extract", text, Some(&problem.path), &problem.why);
    }
    let Progress { files, done, bytes, problems } = &summary.progress;
    let ms = began.elapsed().as_millis();
    let numbers: [(&str, &dyn Display); 5] =
        [("files", files), ("done", done), ("bytes", bytes), ("problems", problems), ("ms", &ms)];
    log::info("extract", if summary.stopped { "stopped extracting" } else { "extracted files" }, &numbers);
    Ok(summary)
}

/// Stops the extraction that runs.
#[tauri::command]
pub fn stop(jobs: State<Jobs>) {
    jobs.stop();
}

/// Shows the folder `to` in the file manager.
#[tauri::command]
pub async fn show(to: PathBuf) -> Reply<()> {
    task(act("folio", "show a folder"), move || system::show(&to)).await
}

/// Shows the log in the file manager.
#[tauri::command]
pub async fn show_log() -> Reply<()> {
    task(act("folio", "show the log"), || system::show(&log::path().context(Fault::NoLog)?)).await
}

/// Notes what failed in the interface: the `plugin` of that id, or else the interface itself.
#[tauri::command]
pub fn note(failure: Failure, plugin: Option<String>) {
    let (subject, text) = match plugin {
        Some(id) => ("plugin", format!("could not run {id}")),
        None => ("window", "a part of the window failed".to_owned()),
    };
    log::failed(Level::Error, subject, &text, None, &failure);
}

/// What the settings show of the plugins on this PC.
#[derive(Serialize)]
pub struct Plugins {
    plugins: Vec<Installed>,
    /// The folder that they lie in.
    folder: PathBuf,
    /// Whether Windows opens a packed plugin with this program, or `None` on another system.
    opens: Option<bool>,
}

/// Runs `work` on the plugins, as [`task`] does.
async fn kept<T: Send + 'static>(
    what: &'static str,
    app: tauri::AppHandle,
    work: impl FnOnce(&Store) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    task(act("plugin", what), move || work(&app.state::<Store>())).await
}

#[tauri::command]
pub async fn plugins(app: tauri::AppHandle) -> Reply<Plugins> {
    kept("list the plugins", app, |store| {
        Ok(Plugins { plugins: store.list()?, folder: store.folder()?, opens: filetype::is_ours() })
    })
    .await
}

/// Returns the packed plugin that Folio was started with, or null.
#[tauri::command]
pub fn plugin_asked() -> Option<PathBuf> {
    std::env::args_os().nth(1).map(PathBuf::from).filter(|path| path.is_file())
}

/// Reads the packed plugin at `path`, for a person to decide on.
#[tauri::command]
pub async fn plugin_offer(app: tauri::AppHandle, path: PathBuf) -> Reply<Offer> {
    kept("read a plugin to add", app, move |store| store.offer(&path)).await
}

/// Adds and allows the plugin that was offered with `sum`.
#[tauri::command]
pub async fn plugin_add(app: tauri::AppHandle, path: PathBuf, sum: String) -> Reply<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    kept("add a plugin", app, move |store| store.add(&path, &sum)).await?;
    log::info("plugin", &format!("added {name}"), &[]);
    Ok(())
}

/// Lets a plugin run with the files of `sum`, or no longer if that is null.
#[tauri::command]
pub async fn plugin_allow(app: tauri::AppHandle, id: String, sum: Option<String>) -> Reply<()> {
    let done = format!("turned {id} {}", if sum.is_some() { "on" } else { "off" });
    kept("turn a plugin on or off", app, move |store| store.allow(&id, sum.as_deref())).await?;
    log::info("plugin", &done, &[]);
    Ok(())
}

#[tauri::command]
pub async fn plugin_remove(app: tauri::AppHandle, id: String) -> Reply<()> {
    let done = format!("removed {id}");
    kept("remove a plugin", app, move |store| store.remove(&id)).await?;
    log::info("plugin", &done, &[]);
    Ok(())
}

/// Has Windows open packed plugins with this program, or no longer.
#[tauri::command]
pub async fn plugin_opens(ours: bool) -> Reply<()> {
    task(act("plugin", "change how Windows opens plugins"), move || filetype::set_ours(ours)).await
}

/// Returns a packet with the files of a plugin that is on.
#[tauri::command]
pub async fn plugin_files(app: tauri::AppHandle, id: String) -> Reply<Response> {
    kept("start a plugin", app, move |store| store.files(&id).map(Response::new)).await
}

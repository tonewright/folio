// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Folio, a read-only browser for the files of games. This is the Tauri side: it opens archives, lists
//! their files and reads what the interface in `src/` shows.
//!
//! Besides this file, only [`commands`] and the page of [`plugins::sandbox`] know Tauri. Each of the others does one thing and
//! can be tested alone.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod catalogue;
mod commands;
mod engine;
mod explorer;
mod extract;
mod fault;
mod hands;
mod input;
mod kept;
mod kind;
mod library;
mod lock;
mod log;
mod names;
mod packet;
mod plugins;
mod private;
mod process;
mod profiles;
#[cfg(test)]
mod tests;
mod views;
mod whole;

use fault::Fault;
use log::Level;
use plugins::Store;
use std::path::PathBuf;
use tauri::{Manager, RunEvent};

/// Notes each panic with its place, which nothing else tells.
fn note_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let place = panic.location().map(ToString::to_string).unwrap_or_default();
        let failure = Fault::Internal.because(panic.payload_as_str().unwrap_or_default().to_owned()).into();
        log::failed(Level::Error, "folio", &format!("panicked at {place}"), None, &failure);
        before(panic);
    }));
}

fn main() {
    note_panics();
    tauri::Builder::default()
        .manage(commands::Active::default())
        .manage(extract::Jobs::default())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let named = |name| std::env::var_os(name).map(PathBuf::from);
            let data = named("FOLIO_DATA");
            let logs = data.as_ref().map_or_else(|| app.path().app_log_dir(), |data| Ok(data.join("logs")))?;
            let home = data.map_or_else(|| app.path().app_data_dir(), Ok)?;
            log::start(&logs);
            app.manage(Store::new(home, named("FOLIO_PLUGINS")));
            Ok(())
        })
        .register_uri_scheme_protocol(plugins::sandbox::SCHEME, |_, request| plugins::sandbox::serve(&request))
        .invoke_handler(tauri::generate_handler![
            commands::games,
            commands::presets,
            commands::mount,
            commands::close,
            commands::folders,
            commands::search,
            commands::place,
            commands::kinds,
            commands::thumbnails,
            commands::about,
            commands::picture,
            commands::model,
            commands::geometry,
            commands::buffers,
            commands::level,
            commands::partners,
            commands::motion,
            commands::material,
            commands::text,
            commands::image,
            commands::uses,
            commands::nodes,
            commands::properties,
            commands::table,
            commands::rows,
            commands::bytes,
            commands::find,
            commands::measure,
            commands::extract,
            commands::stop,
            commands::show,
            commands::show_log,
            commands::note,
            commands::plugins,
            commands::plugin_asked,
            commands::plugin_offer,
            commands::plugin_add,
            commands::plugin_allow,
            commands::plugin_remove,
            commands::plugin_opens,
            commands::plugin_files,
        ])
        .build(tauri::generate_context!())
        .expect("Folio could not start")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<extract::Jobs>().finish();
            }
        });
}

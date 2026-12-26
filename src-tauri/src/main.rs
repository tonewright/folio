// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Folio, a read-only browser for the files of Unreal Engine games. This is the Tauri side: it opens archives, searches
//! their paths and reads what the interface in `src/` shows.
//!
//! [`commands`] is the only module that knows Tauri. Each of the others does one thing and can be tested alone.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod engine;
mod input;
mod keys;
mod library;
mod packet;
mod preview;
mod process;
mod profiles;
mod search;
#[cfg(test)]
mod tests;

fn main() {
    tauri::Builder::default()
        .manage(commands::Active::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::sample,
            commands::games,
            commands::mount,
            commands::close,
            commands::search,
            commands::preview,
            commands::thumbnails
        ])
        .run(tauri::generate_context!())
        .expect("Folio could not start");
}

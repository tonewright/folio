// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Folio, a read-only browser for the files of Unreal Engine games. This is the Tauri side: it opens archives, lists
//! their files and reads what the interface in `src/` shows.
//!
//! [`commands`] is the only module that knows Tauri. Each of the others does one thing and can be tested alone.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalogue;
mod commands;
mod document;
mod engine;
mod hands;
mod input;
mod kept;
mod keys;
mod kind;
mod library;
mod packet;
mod process;
mod profiles;
#[cfg(test)]
mod tests;
mod views;

fn main() {
    tauri::Builder::default()
        .manage(commands::Active::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::sample,
            commands::games,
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
            commands::material,
            commands::text,
            commands::image,
            commands::uses,
            commands::nodes,
            commands::table,
            commands::rows,
            commands::bytes,
            commands::find,
        ])
        .run(tauri::generate_context!())
        .expect("Folio could not start");
}

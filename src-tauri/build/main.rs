// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Generates the sample library that Folio carries, then runs Tauri's own build step.

mod sample;
mod study;
mod vessel;

use std::path::Path;

fn main() {
    println!("cargo::rerun-if-changed=build");
    sample::generate(Path::new(&std::env::var("OUT_DIR").unwrap()));
    tauri_build::build()
}

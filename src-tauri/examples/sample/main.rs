// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Writes a made-up game to a folder, to try Folio on and to take the README's pictures of: `npm run sample`. The tests open
//! it too, and Folio itself does not carry it.

mod library;

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let dir = PathBuf::from(std::env::args_os().nth(1).expect("a folder to write to"));
    std::fs::create_dir_all(&dir)?;
    for (name, bytes) in library::files() {
        std::fs::write(dir.join(name), bytes)?;
    }
    println!("{}", std::path::absolute(dir)?.display());
    Ok(())
}

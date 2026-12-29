// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Plugins: what one is made of, where they are kept, and the sandbox they run in. `docs/PLUGINS.md` describes them to their
//! authors.
//!
//! No plugin runs in here. The interface runs it in a sandboxed frame, and answers what it asks for.

pub mod filetype;
mod manifest;
mod package;
pub mod sandbox;
mod store;

pub use store::{Installed, Offer, Store};

#[cfg(test)]
mod tests;

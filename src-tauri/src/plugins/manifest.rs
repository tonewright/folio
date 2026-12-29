// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! `plugin.json`, which says what a plugin is and what it reads.

use crate::kind::Kind;
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The version of what a plugin finds in its sandbox and can write in its manifest. Whatever is added to either adds one, so
/// that an older Folio can say that it is too old. Plugins of every earlier version go on working.
const API: u32 = 1;

/// What a plugin may ask for. `READS` in `src/plugins/reads.js` answers each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Read {
    Pixels,
    /// The bytes of a texture's levels, as the game stores them.
    Level,
    Geometry,
    /// The buffers of a model's meshes, as the game hands them to the graphics card.
    Buffers,
    Bytes,
    Material,
    Properties,
    /// What the open file refers to, and the same reads of those files.
    Uses,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The oldest [`API`] that has all it needs.
    api: u32,
    pub id: String,
    pub name: String,
    /// Three numbers with dots between them.
    version: String,
    author: String,
    #[serde(default)]
    description: String,
    /// What it is called in other languages, by their ids in the interface.
    #[serde(default)]
    translations: BTreeMap<String, Words>,
    /// The kinds of files that it has something to say of.
    kinds: Vec<Kind>,
    #[serde(default)]
    pub reads: Vec<Read>,
}

/// A manifest's texts in one language. One that is left out stays as it is.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Words {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
}

/// The one field that every version of the file has.
#[derive(Deserialize)]
struct Version {
    api: u32,
}

/// Whether `id` can name a plugin, and so a folder: letters in lower case, digits and hyphens.
pub fn is_id(id: &str) -> bool {
    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    (1..=40).contains(&id.len()) && id.bytes().all(plain) && !id.starts_with('-')
}

fn is_version(text: &str) -> bool {
    let parts: Vec<_> = text.split('.').collect();
    parts.len() == 3 && parts.iter().all(|part| part.parse::<u32>().is_ok())
}

impl Manifest {
    pub fn read(bytes: &[u8]) -> Result<Self> {
        const UNREADABLE: &str = "This plugin has a faulty plugin.json";
        let Version { api } = serde_json::from_slice(bytes).context(UNREADABLE)?;
        ensure!(api <= API, "This plugin needs a newer Folio.");
        let manifest: Self = serde_json::from_slice(bytes).context(UNREADABLE)?;
        manifest.check().context(UNREADABLE)?;
        Ok(manifest)
    }

    /// Fails for a field that says nothing or would not fit where it is shown.
    fn check(&self) -> Result<()> {
        ensure!(self.api > 0, "api");
        ensure!(is_id(&self.id), "id");
        ensure!(is_version(&self.version), "version");
        ensure!(!self.kinds.is_empty() && self.kinds.len() <= Kind::ALL.len(), "kinds");
        ensure!(self.reads.iter().enumerate().all(|(i, read)| !self.reads[..i].contains(read)), "reads");
        // Characters that turn the order of the text around them could make it say something else.
        let turns = |c: char| matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
        let shown =
            |text: &str, most| text.chars().count() <= most && !text.chars().any(|c| c.is_control() || turns(c));
        let named = |text: &str, most| shown(text, most) && !text.trim().is_empty();
        ensure!(named(&self.name, 40), "name");
        ensure!(named(&self.author, 60), "author");
        ensure!(shown(&self.description, 200), "description");
        let translated = |words: &Words| {
            words.name.iter().all(|name| named(name, 40)) && words.description.iter().all(|text| shown(text, 200))
        };
        ensure!(self.translations.len() <= 40 && self.translations.values().all(translated), "translations");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn read(change: impl FnOnce(&mut Value)) -> Result<Manifest> {
        let mut held = json!({
            "api": 1, "id": "hashes", "name": "Hashes", "version": "1.0.0", "author": "Someone",
            "kinds": ["texture"], "reads": ["pixels"],
        });
        change(&mut held);
        Manifest::read(held.to_string().as_bytes())
    }

    #[test]
    fn a_manifest_says_what_is_wrong_with_it() {
        assert_eq!(read(|_| ()).unwrap().reads, [Read::Pixels]);
        let error = |name: &str, value: Value| format!("{:#}", read(|held| held[name] = value).unwrap_err());
        for (field, value) in [
            ("api", json!(0)),
            ("id", json!("../up")),
            ("id", json!("Upper")),
            ("name", json!(" ")),
            ("name", json!("a\nb")),
            ("author", json!("a\u{202e}b")),
            ("reads", json!(["pixels", "pixels"])),
            ("version", json!("1.0")),
            ("author", json!("")),
            ("kinds", json!([])),
            ("translations", json!({ "de": { "name": "" } })),
        ] {
            let error = error(field, value);
            assert!(error.ends_with(&format!("faulty plugin.json: {field}")), "{error}");
        }
        assert!(error("reads", json!(["disk"])).contains("disk"));
        assert!(error("network", json!(true)).contains("network"));
        // Whatever else a later one has, this is what a person has to know of it.
        assert_eq!(error("api", json!(2)), "This plugin needs a newer Folio.");
    }
}

// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The plugins on this PC, each in a folder of its own, and which of them a person has allowed.

use super::manifest::{is_id, Manifest, Read};
use super::package::Package;
use crate::lock::lock;
use crate::packet::packet;
use crate::whole;
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const UNSAVED: &str = "Could not save the plugins";
const MISSING: &str = "This plugin is no longer there.";

/// The files of the plugins that a person has allowed, by the id of each. Whatever else lies in its folder does not run.
type Allowed = BTreeMap<String, String>;

pub struct Store {
    /// Where the plugins and what is allowed are kept.
    home: PathBuf,
    /// A folder of plugins that their author works on, which run as they are.
    own: Option<PathBuf>,
    /// Held while the plugins are read or changed.
    turn: Mutex<()>,
}

/// A plugin that lies in the folder.
#[derive(Debug, PartialEq, Serialize)]
pub struct Installed {
    /// The name of its folder.
    pub id: String,
    /// `None` for one that cannot be read, of which `problem` says why.
    pub manifest: Option<Manifest>,
    pub problem: Option<String>,
    /// What tells its files from any others.
    pub sum: String,
    pub on: bool,
    /// Whether it was allowed with other files than it has now.
    pub changed: bool,
    /// Whether its author works on it, so that it is always on.
    pub own: bool,
}

/// A packed plugin that a person is asked about.
#[derive(Serialize)]
pub struct Offer {
    pub manifest: Manifest,
    pub sum: String,
    /// The plugin that it takes the place of.
    pub replaces: Option<Manifest>,
    /// What it reads that the plugin it replaces does not.
    pub more: Vec<Read>,
}

/// The header of the files of a plugin, which follow one after the other.
#[derive(Serialize)]
struct Files<'a> {
    files: Vec<(&'a str, usize)>,
}

impl Store {
    /// Makes the store in the folder `home`, and of the plugins in the folder `own` if there is one.
    pub fn new(home: PathBuf, own: Option<PathBuf>) -> Self {
        Self { home, own, turn: Mutex::default() }
    }

    /// Returns the folder that the plugins lie in, which is there from now on.
    pub fn folder(&self) -> Result<PathBuf> {
        let folder = self.home.join("plugins");
        fs::create_dir_all(&folder).context(UNSAVED)?;
        Ok(folder)
    }

    /// Returns the folder of a plugin, and whether it is one that its author works on, which goes before another.
    fn place(&self, id: &str) -> Result<(PathBuf, bool)> {
        ensure!(is_id(id), MISSING);
        let own = self.own.iter().map(|folder| folder.join(id)).find(|folder| folder.is_dir());
        Ok(match own {
            Some(folder) => (folder, true),
            None => (self.folder()?.join(id), false),
        })
    }

    fn allowed(&self) -> Result<Allowed> {
        match fs::read(self.home.join("plugins.json")) {
            // Without what it said, each plugin has to be allowed again.
            Ok(text) => Ok(serde_json::from_slice(&text).unwrap_or_default()),
            Err(why) if why.kind() == ErrorKind::NotFound => Ok(Allowed::new()),
            Err(why) => Err(why).context("Could not read the plugin"),
        }
    }

    fn allow_as(&self, id: &str, sum: Option<&str>) -> Result<()> {
        let mut allowed = self.allowed()?;
        match sum {
            Some(sum) => _ = allowed.insert(id.into(), sum.into()),
            None => _ = allowed.remove(id),
        }
        whole::write(&self.home.join("plugins.json"), &serde_json::to_vec_pretty(&allowed)?).context(UNSAVED)
    }

    /// Returns every plugin, also those that do not run, by their ids.
    pub fn list(&self) -> Result<Vec<Installed>> {
        let _turn = lock(&self.turn);
        let allowed = self.allowed()?;
        let mut found = BTreeMap::new();
        let folders = [Some((self.folder()?, false)), self.own.clone().map(|own| (own, true))];
        for (folder, own) in folders.into_iter().flatten() {
            for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
                let id = entry.file_name().to_string_lossy().into_owned();
                // One that is being written or removed starts with a dot.
                if entry.path().is_dir() && !id.starts_with('.') {
                    found.insert(id.clone(), installed(&entry.path(), id, own, &allowed));
                }
            }
        }
        Ok(found.into_values().collect())
    }

    /// Reads the packed plugin at `path`, for a person to decide on.
    pub fn offer(&self, path: &Path) -> Result<Offer> {
        let package = Package::packed(path)?;
        let sum = package.sum();
        let _turn = lock(&self.turn);
        let held = self.folder()?.join(&package.manifest.id);
        let replaces = Package::unpacked(&held).ok().map(|held| held.manifest);
        let had = replaces.as_ref().map(|held| &*held.reads).unwrap_or_default();
        let more = package.manifest.reads.iter().copied().filter(|read| !had.contains(read)).collect();
        Ok(Offer { sum, more, replaces, manifest: package.manifest })
    }

    /// Adds the packed plugin at `path` and allows it, if it still is the one of `sum`.
    pub fn add(&self, path: &Path, sum: &str) -> Result<()> {
        let package = Package::packed(path)?;
        ensure!(package.sum() == sum, "This plugin file has changed. Add it again.");
        let _turn = lock(&self.turn);
        let (folder, id) = (self.folder()?, &package.manifest.id);
        let (new, held) = (folder.join(format!(".new-{id}")), folder.join(id));
        if new.exists() {
            fs::remove_dir_all(&new).context(UNSAVED)?;
        }
        package.write(&new).context(UNSAVED)?;
        discard(&folder, id)?;
        fs::rename(&new, &held).context(UNSAVED)?;
        self.allow_as(id, Some(sum))
    }

    /// Lets a plugin run with the files of `sum`, or no longer.
    pub fn allow(&self, id: &str, sum: Option<&str>) -> Result<()> {
        let _turn = lock(&self.turn);
        self.allow_as(id, sum)
    }

    /// Removes a plugin.
    pub fn remove(&self, id: &str) -> Result<()> {
        // A plugin that cannot be read may have a folder of any name, but it is one of the folder's own.
        ensure!(Path::new(id).file_name().is_some_and(|name| name == id), MISSING);
        let _turn = lock(&self.turn);
        discard(&self.folder()?, id)?;
        self.allow_as(id, None)
    }

    /// Returns a packet with the files of a plugin that is on.
    pub fn files(&self, id: &str) -> Result<Vec<u8>> {
        let _turn = lock(&self.turn);
        let (folder, own) = self.place(id)?;
        ensure!(folder.is_dir(), MISSING);
        let package = read(&folder, id)?;
        ensure!(
            own || self.allowed()?.get(id) == Some(&package.sum()),
            "This plugin has changed. Turn it on again in Settings."
        );
        let files = package.files.iter().map(|(name, bytes)| (&**name, bytes.len())).collect();
        packet(&Files { files }, &package.files.values().flatten().copied().collect::<Vec<_>>())
    }
}

/// Removes the folder of a plugin whole or not at all, as one of its files may be open elsewhere.
fn discard(folder: &Path, id: &str) -> Result<()> {
    let (held, old) = (folder.join(id), folder.join(format!(".old-{id}")));
    if old.exists() {
        fs::remove_dir_all(&old).context(UNSAVED)?;
    }
    if held.exists() {
        fs::rename(&held, &old).context(UNSAVED)?;
        // What is left of it is no plugin any more, and goes with the next one.
        let _ = fs::remove_dir_all(&old);
    }
    Ok(())
}

/// Reads the plugin `id` in its folder.
fn read(folder: &Path, id: &str) -> Result<Package> {
    let package = Package::unpacked(folder)?;
    ensure!(package.manifest.id == id, "This plugin’s folder must be named like its id.");
    Ok(package)
}

fn installed(folder: &Path, id: String, own: bool, allowed: &Allowed) -> Installed {
    match read(folder, &id) {
        Ok(package) => {
            let (sum, held) = (package.sum(), allowed.get(&id));
            let on = own || held == Some(&sum);
            Installed {
                changed: held.is_some() && !on,
                id,
                manifest: Some(package.manifest),
                problem: None,
                sum,
                on,
                own,
            }
        }
        Err(why) => {
            let problem = Some(format!("{why:#}"));
            Installed { id, manifest: None, problem, sum: String::new(), on: false, changed: false, own }
        }
    }
}

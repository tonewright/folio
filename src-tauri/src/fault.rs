// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What can go wrong, each as a code. `src/faults.js` has the sentence that a person reads for it.

use crate::private::private;
use anyhow::Error;
use serde::{Deserialize, Serialize};
use std::fmt::{self, Display};

/// Why something that a person asked for could not be done. An error carries one as its context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fault {
    // Opening a game.
    NoGame,
    GameRunning,
    GameUnchecked,
    GameChanged,
    NoFolders,
    FolderUnread,
    NoUnrealFiles,
    NoUnityFiles,
    NoPreset,
    KeysUnread,
    KeysLarge,
    KeysEmpty,
    KeysLines,
    KeysJson,
    KeysTables,
    MappingsKind,
    MappingsUnread,
    MappingsLarge,
    LayoutsUnread,
    LayoutsLarge,
    // Reading a file.
    NeedsMappings,
    NeedsLayouts,
    NeedsPreset,
    NeedsKey,
    NeedsFile,
    NotFound,
    FileUnread,
    DamagedFile,
    UnsupportedFile,
    LargeFile,
    NoPart,
    ManyProperties,
    ManyFiles,
    FindEmpty,
    FindDigits,
    NotATable,
    NotAMaterial,
    NotAPicture,
    NotATexture,
    EmptyTexture,
    TextureNotInstalled,
    LargeTexture,
    UnsupportedTexture,
    NoLevel,
    NotAModel,
    ModelNotInstalled,
    DamagedModel,
    LargeModel,
    NoBones,
    NotAnAnimation,
    AnimationNotInstalled,
    LongAnimation,
    UnfitAnimation,
    NoSkeleton,
    // Extracting.
    ExtractionRuns,
    NothingToExtract,
    NoTarget,
    TargetInGame,
    NoSpace,
    DiskFull,
    BadName,
    FileUnwritten,
    FolderGone,
    // Plugins.
    NotAPlugin,
    PluginNames,
    LargePlugin,
    PluginNoScript,
    PluginManifest,
    PluginNewer,
    PluginUnread,
    PluginGone,
    PluginFolder,
    PluginChanged,
    PluginFileChanged,
    PluginsUnsaved,
    PluginsOpening,
    PluginFailed,
    PluginSlow,
    // Folio itself.
    NoLog,
    /// A mistake in Folio itself, or what nothing here names.
    Internal,
}

impl Fault {
    /// Returns an error of this fault with its technical `cause`, which a person sees only among the details.
    pub fn because(self, cause: impl Display + fmt::Debug + Send + Sync + 'static) -> Error {
        Error::msg(cause).context(self)
    }
}

/// Its code, such as `needs-mappings`.
impl Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

impl std::error::Error for Fault {}

/// An error as the interface gets it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub code: Fault,
    /// The technical causes, each after ": ", in English and without anything [private].
    pub cause: Option<String>,
}

impl Failure {
    /// Returns the error again.
    pub fn into_error(self) -> Error {
        match self.cause {
            Some(cause) => self.code.because(cause),
            None => self.code.into(),
        }
    }
}

impl From<&Error> for Failure {
    fn from(error: &Error) -> Self {
        let code = error.downcast_ref().copied().unwrap_or(Fault::Internal);
        let own = code.to_string();
        let causes: Vec<_> = error.chain().map(ToString::to_string).filter(|cause| *cause != own).collect();
        Self { code, cause: (!causes.is_empty()).then(|| private(&causes.join(": "))) }
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::from(&error)
    }
}

impl From<Fault> for Failure {
    fn from(code: Fault) -> Self {
        Self { code, cause: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    #[test]
    fn a_failure_has_the_code_of_its_error_and_the_other_causes() {
        let error = Err::<(), _>(Error::msg("too short")).context("m_Bones").context(Fault::DamagedModel).unwrap_err();
        let told = serde_json::to_value(Failure::from(&error)).unwrap();
        assert_eq!(told, serde_json::json!({ "code": "damaged-model", "cause": "m_Bones: too short" }));
        assert_eq!(Failure::from(Error::new(Fault::NoGame)), Failure { code: Fault::NoGame, cause: None });
        assert_eq!(Failure::from(Error::msg("odd")), Failure { code: Fault::Internal, cause: Some("odd".into()) });
    }
}

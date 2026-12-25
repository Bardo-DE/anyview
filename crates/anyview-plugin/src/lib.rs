//! Plugins as values (ARCHITECTURE section 2l). Codecs and every other piece of code that
//! is copyleft or patent-encumbered run as separate programs the person installs; this crate is
//! the pure half of knowing about them: the manifest a plugin installs (`Manifest`, the
//! envelope around the viewer's `Provision`s), the registry that says which plugin serves a kind
//! and capability (`Plugins`) and the package to suggest when none does (`MissingPlugin`). Finding
//! the manifests on disk and talking to the programs belong to `anyview-system`.
//!
//! Every public item is reached from this root, once.

#![warn(missing_docs)]

mod envelope;
mod error;
mod extension_id;
mod handles;
mod manifest;
mod missing;
mod provision;
mod ranking;
mod registry;
mod suggest;

pub use envelope::{
    Entry, InvalidIdError, InvalidVersionError, PathReach, Provides, Refusal, Version,
};
pub use error::{PluginError, ProvisionFault};
pub use extension_id::{EXTENSION_FOLDERS, current_id, package_extension_id, shipped_extension_id};
pub use handles::{Handles, Subject};
pub use manifest::{Manifest, PathRole, PluginId, Program};
pub use missing::{MissingPlugin, Package, suggested_package};
pub use provision::{ExportProvision, PlayProvision, Player, Provision, TargetName};
pub use registry::{Candidate, Installed, Origin, Plugins, Readiness, Route, Unusable};

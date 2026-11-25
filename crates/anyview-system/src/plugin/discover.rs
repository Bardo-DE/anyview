//! Finding the plugins: the Extensions under `bardo/extensions` in the data directories, whether
//! the programs they name are there, and which are turned off. The scan is the desktop's
//! (`ui-extensions`), the entries are this viewer's (`anyview-plugin`), the ranking is
//! plugin-host's; this names the roots.

use anyview_platform::Env;
use anyview_plugin::{OffPlugin, PluginError, Plugins, Provision};
use anyview_plugin_protocol::PROTOCOL_VERSION;
use plugin_host::manifest::{ManifestError, Raw, RawCapability};
use plugin_host::registry::{Candidate, Registry};
use plugin_host::{Reparsed, reparse};
use settings_store_fs::{ConfigRoot, Store};
use settings_types::AppName;
use std::convert::Infallible;
use std::path::{Path, PathBuf};
use ui_extensions::{ExtensionId, ExtensionsFile, Search};

/// The file an Extension's folder holds its manifest in (`ui-extensions` keeps the name to itself;
/// it is only used to say which file a refusal is about).
const MANIFEST_FILE: &str = "extension.toml";

/// A manifest file that is not a plugin.
pub type Rejected = plugin_host::Rejected<Provision>;

/// What was found: the registry, and each file that could not become a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    /// The plugins that can be used, the ones that were found and cannot be, and the ones that
    /// are turned off.
    pub plugins: Plugins,
    /// Manifest files that were unreadable, malformed or misnamed.
    pub rejected: Vec<Rejected>,
}

/// Reads every Extension manifest in `$XDG_DATA_HOME/bardo/extensions` (the person's) and in each
/// of `$XDG_DATA_DIRS` (the system's, most important first), as `env` names them. A file that is not a usable manifest is listed in
/// `rejected` and skipped; nothing here fails.
#[must_use]
pub fn discover(env: &Env) -> Discovery {
    discover_in(env, &env.dirs.data)
}

/// [`discover`] with `folder` as the person's data directory, whose `bardo/extensions` is read
/// first: a host that keeps its plugins elsewhere (a development tree, a portable install) names
/// the folder, and `env`'s system directories still follow.
///
/// A plugin is usable when its program is there and its protocol is one this viewer speaks; those
/// are set aside before anything is ranked, so a person's copy that cannot run never hides a
/// system one that can. Of the usable copies of one id the higher protocol wins, then the
/// person's over the system's, then the newer version. An Extension turned off in
/// `bardo/extensions.toml` (in `env`'s config directory) serves nothing and is listed in
/// [`Plugins::off`].
#[must_use]
pub fn discover_in(env: &Env, folder: &Path) -> Discovery {
    let off = off_ids(env);
    let found = Search::new(folder, &env.dirs.data_dirs).scan(&off);
    let mut rejected: Vec<Rejected> = found
        .rejected
        .into_iter()
        .map(|refused| Rejected::new(refused.file, retyped(refused.error)))
        .collect();

    let on = typed(found.candidates, &mut rejected);
    let mut turned_off = Vec::new();
    for apart in found.off {
        turned_off.extend(typed(apart.candidates, &mut rejected));
    }

    let registry = Registry::resolve(on, PROTOCOL_VERSION);
    let off_plugins = Registry::resolve(turned_off, PROTOCOL_VERSION)
        .installed()
        .iter()
        .map(|plugin| {
            OffPlugin::new(
                plugin.manifest.id.as_str(),
                plugin.manifest.name.clone(),
                plugin.manifest.provides.clone(),
            )
        })
        .collect();
    Discovery {
        plugins: Plugins::from(registry).with_off(off_plugins),
        rejected,
    }
}

/// The ids turned off in `bardo/extensions.toml` in `env`'s config directory. A file that is not
/// there, or cannot be read, turns nothing off.
fn off_ids(env: &Env) -> Vec<ExtensionId> {
    let store = Store::new(ConfigRoot::Scratch(env.dirs.config.clone()), AppName::BARDO);
    store.load::<ExtensionsFile>().value.off_ids()
}

/// `scanned`, the Extensions a scan kept with their entries raw, as this viewer's candidates:
/// the entries of its six words, read and checked. An Extension with none of them (a look, file
/// icons) is not a plugin and is left out; one whose entry is refused goes to `rejected`.
fn typed(scanned: Vec<Candidate<Raw>>, rejected: &mut Vec<Rejected>) -> Vec<Candidate<Provision>> {
    let mut candidates = Vec::new();
    for raw in scanned {
        let file = manifest_file(&raw);
        match reparse::<Provision>(raw) {
            Ok(Reparsed {
                candidate: Some(candidate),
                ..
            }) => candidates.push(candidate),
            Ok(Reparsed {
                candidate: None, ..
            }) => {}
            Err(error) => rejected.push(Rejected::new(file, error)),
        }
    }
    candidates
}

/// The manifest `raw` was read from, for a refusal to name.
fn manifest_file(raw: &Candidate<Raw>) -> PathBuf {
    match raw
        .manifest
        .provides
        .first()
        .and_then(|entry| entry.folder())
    {
        Some(folder) => folder.join(MANIFEST_FILE),
        None => PathBuf::from(raw.manifest.id.as_str()),
    }
}

/// A refusal of a raw scan as this viewer's own type. The scan reads no entries, so only the
/// reasons about the file and the envelope can occur; any other is said in words.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "plugin-host's ManifestError is non_exhaustive, so a foreign match needs a fallback"
)]
fn retyped(error: ManifestError<RawCapability, Infallible>) -> PluginError {
    match error {
        ManifestError::Unreadable { kind } => PluginError::Unreadable { kind },
        ManifestError::Syntax { reason } => PluginError::Syntax { reason },
        ManifestError::IdInvalid { id } => PluginError::IdInvalid { id },
        ManifestError::IdFolderMismatch { id, folder } => {
            PluginError::IdFolderMismatch { id, folder }
        }
        ManifestError::NameEmpty => PluginError::NameEmpty,
        ManifestError::VersionInvalid { version } => PluginError::VersionInvalid { version },
        ManifestError::PathEscapes { path } => PluginError::PathEscapes { path },
        ManifestError::ProtocolZero => PluginError::ProtocolZero,
        ManifestError::NothingProvided => PluginError::NothingProvided,
        other => PluginError::Syntax {
            reason: other.to_string(),
        },
    }
}

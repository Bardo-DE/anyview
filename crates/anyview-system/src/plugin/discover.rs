//! Finding the plugins: the Extensions under `anyview/extensions` in the data directories, and
//! whether the programs they name are there. The manifests and their ranking are `anyview-plugin`'s;
//! this names the roots and looks at the disk.

use anyview_platform::Env;
use anyview_plugin::{
    Candidate, EXTENSION_FOLDERS, Manifest, Origin, PathReach, PathRole, PluginError, Plugins,
    Provides, Readiness, current_id,
};
use std::fs;
use std::path::{Path, PathBuf};

/// The file an Extension's folder holds its manifest in.
const MANIFEST_FILE: &str = "extension.toml";

/// A manifest file that is not a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    /// The file.
    pub file: PathBuf,
    /// Why not.
    pub error: PluginError,
}

/// What was found: the registry, and each file that could not become a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    /// The plugins that can be used, and the ones that were found and cannot be.
    pub plugins: Plugins,
    /// Manifest files that were unreadable, malformed or misnamed.
    pub rejected: Vec<Rejected>,
}

/// Reads every Extension manifest in the [`EXTENSION_FOLDERS`] of `$XDG_DATA_HOME` (the person's)
/// and of each of `$XDG_DATA_DIRS` (the system's, most important first), as `env` names them. A file that is
/// not a usable manifest is listed in `rejected` and skipped; nothing here fails.
#[must_use]
pub fn discover(env: &Env) -> Discovery {
    discover_in(env, &env.dirs.data)
}

/// [`discover`] with `folder` as the person's data directory, which is read
/// first: a host that keeps its plugins elsewhere (a development tree, a portable install) names
/// the folder, and `env`'s system directories still follow.
///
/// A plugin is usable when its program is there and its protocol is one this viewer speaks; those
/// are set aside before anything is ranked, so a person's copy that cannot run never hides a
/// system one that can. Of the usable copies of one id the higher protocol wins, then the
/// person's over the system's, then the newer version.
#[must_use]
pub fn discover_in(env: &Env, folder: &Path) -> Discovery {
    let roots = std::iter::once((Origin::User, folder)).chain(
        env.dirs
            .data_dirs
            .iter()
            .map(|dir| (Origin::System, dir.as_path())),
    );
    let mut candidates = Vec::new();
    let mut rejected = Vec::new();
    for (origin, root) in roots {
        let found = EXTENSION_FOLDERS
            .iter()
            .flat_map(|folder| extension_folders(&root.join(folder)));
        for extension in found {
            let file = extension.join(MANIFEST_FILE);
            match read(&file, &extension) {
                Ok(Some(manifest)) => {
                    let readiness = readiness(&manifest, &extension);
                    candidates.push(Candidate {
                        manifest,
                        origin,
                        readiness,
                    });
                }
                // An Extension with no word of the viewer's is not a plugin of its.
                Ok(None) => {}
                Err(error) => rejected.push(Rejected { file, error }),
            }
        }
    }
    Discovery {
        plugins: Plugins::resolve(candidates),
        rejected,
    }
}

/// The folders directly inside `parent` that hold a manifest, by name; none when `parent` cannot
/// be listed.
fn extension_folders(parent: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join(MANIFEST_FILE).is_file())
        .collect();
    folders.sort();
    folders
}

fn read(file: &Path, folder: &Path) -> Result<Option<Manifest>, PluginError> {
    let text =
        fs::read_to_string(file).map_err(|error| PluginError::Unreadable { kind: error.kind() })?;
    let Some(mut manifest) = Manifest::read_in_folder(&text, folder)? else {
        return Ok(None);
    };
    // The folder is named for the id as written; the viewer knows the plugin by its current one.
    manifest.check_folder_name(folder)?;
    manifest.id = current_id(manifest.id);
    Ok(Some(manifest))
}

/// The first path the manifest names that is missing, cannot be run or leaves its `folder`, or
/// `Ready`.
fn readiness(manifest: &Manifest, folder: &Path) -> Readiness {
    let program = manifest.program.iter().map(|program| {
        (
            program.path.as_path(),
            PathRole::Executable,
            PathReach::Anywhere,
        )
    });
    let entries = manifest.provides.iter().flat_map(|entry| {
        let reach = entry.reach();
        entry
            .paths()
            .into_iter()
            .map(move |(path, role)| (path, role, reach))
    });
    let problem = program
        .chain(entries)
        .find_map(|(path, role, reach)| check(path, role, reach, folder).err());
    match problem {
        Some(error) => Readiness::Unready(error),
        None => Readiness::Ready,
    }
}

fn check(path: &Path, role: PathRole, reach: PathReach, folder: &Path) -> Result<(), PluginError> {
    confined(folder, path, reach)?;
    let meta = fs::metadata(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            PluginError::FileMissing {
                path: path.to_path_buf(),
            }
        } else {
            PluginError::Unreadable { kind: error.kind() }
        }
    })?;
    let runnable = meta.is_file() && is_executable(&meta);
    match role {
        PathRole::Executable if !runnable => Err(PluginError::NotExecutable {
            path: path.to_path_buf(),
        }),
        PathRole::Library if !meta.is_file() => Err(PluginError::FileMissing {
            path: path.to_path_buf(),
        }),
        PathRole::Executable | PathRole::Library => Ok(()),
    }
}

/// Refuses a path that is not in `folder`, or is but reaches out of it through a link. A path
/// that does not exist is left to the existence check.
fn confined(folder: &Path, path: &Path, reach: PathReach) -> Result<(), PluginError> {
    if !path.starts_with(folder) {
        return match reach {
            PathReach::Anywhere => Ok(()),
            PathReach::Folder => Err(PluginError::PathEscapes {
                path: path.to_path_buf(),
            }),
        };
    }
    match (fs::canonicalize(folder), fs::canonicalize(path)) {
        (Ok(home), Ok(real)) if !real.starts_with(&home) => {
            Err(PluginError::PathEscapes { path: real })
        }
        _ => Ok(()),
    }
}

/// Whether the permission bits let anyone run the file. Where there are none to read, a file is
/// taken to be runnable and starting it says otherwise.
#[cfg(unix)]
fn is_executable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_meta: &fs::Metadata) -> bool {
    true
}

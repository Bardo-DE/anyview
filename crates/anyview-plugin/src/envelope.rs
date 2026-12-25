//! The manifest a plugin installs: the envelope (`id`, `name`, `protocol`, optional `version`,
//! `licence` and `summary`, `[program]`), with each `[[provides]]` table handed to the host's
//! [`Provides`] type.
//!
//! In a folder layout (`<id>/extension.toml`) the id is reverse DNS (`org.example.Paper`) and
//! must be the folder's name, and every path is relative to the folder and stays inside it; only
//! `[program] path` may also be absolute, because a package installs the program elsewhere.

mod confine;
mod error;
mod id;
mod model;
mod parse;
mod provides;
mod version;

pub use error::ManifestError;
pub use id::{InvalidIdError, PluginId};
pub use model::{Manifest, Program};
pub(crate) use provides::absolute;
pub use provides::{Entry, PathReach, PathRole, Provides, Refusal};
pub use version::{InvalidVersionError, Version};

//! The write half of the viewer's memory on disk: the recently-viewed history, the view memory of
//! each file, the versions kept before a save in place, and the safe ways to put a file where one
//! was. `anyview-store` is the read half (the launcher links it); the types both halves share
//! (`History`, `HistoryEntry`, `ResumeLabel`) live there and are used from here.
//!
//! Several programs use the store at once: the viewer writes, a terminal that embeds the viewer may
//! write too, and the launcher reads, even when the viewer is not running. So there is no
//! database: every file is written whole to a temporary name in its own directory, synced, and
//! renamed over the old one, which a reader sees either complete or not at all. Readers take no
//! lock. Writers take turns through an advisory lock file in the store root, and each merges only
//! its own entry into what is on disk, so the last writer wins per file, never per store.
//!
//! The versions kept before a save in place are listed per file:
//!
//! ```no_run
//! use anyview_store::STORE_FOLDER;
//! use anyview_store_writer::Versions;
//! use std::path::Path;
//!
//! let state = Path::new("/home/me/.local/state");
//! let versions = Versions::new(state.join(STORE_FOLDER).join("versions"));
//! for kept in versions.list(Path::new("/home/me/notes.txt"))? {
//!     println!("{}", kept.id);
//! }
//! # Ok::<(), anyview_store_writer::WriterError>(())
//! ```

#![warn(missing_docs)]

mod attrs;
mod clock;
mod details;
mod error;
mod guard;
mod history;
mod io;
mod original;
mod place;
mod prune;
mod record;
mod rekey;
mod save;
mod sweep;
mod sys;
mod versions;
mod writer;

pub use attrs::is_read_only;
pub use clock::{Clock, system_clock};
pub use details::{file_details, general_facts};
pub use error::{WriterError, WriterOp};
pub use history::{HistoryCap, history_after_view};
pub use place::{
    copy_new, free_beside, is_free, is_taken, link_new, partial_beside, rename_noreplace,
};
pub use save::{BackedUp, Durability, Pending, Written};
pub use sweep::{sweep_leftovers, sweep_scratch};
pub use versions::{DEFAULT_CAP, DEFAULT_KEEP, KeepPeriod, SavedAt, Version, VersionId, Versions};
pub use writer::{StoreWriter, ViewRecorded};

//! Fakes for the traits, for the tests of the crates that consume them. Each fake is cheap to
//! clone and its clones share their record, so a test hands one clone to the code under test and
//! keeps the other to read what happened.

mod link;
mod media;
#[cfg(all(feature = "desktop", target_os = "linux"))]
mod mpris_client;
mod picker;
mod plugins;
mod printer;
mod reveal;
mod settings;
mod share;
mod spawn;
mod stacking;

pub use link::FakeLinks;
pub use media::{FakeMediaHandle, FakeMediaSession};
#[cfg(all(feature = "desktop", target_os = "linux"))]
pub use mpris_client::MprisClient;
pub use picker::FakePicker;
pub use plugins::{PluginSet, plugins_with};
pub use printer::FakePrinter;
pub use reveal::FakeReveal;
pub use settings::FakeSettings;
pub use share::FakeShare;
pub use spawn::RecordingSpawn;
pub use stacking::{FakeStacking, StackingSupport};

use std::sync::{Mutex, MutexGuard, PoisonError};

/// The record behind a lock. A test that panicked while holding it left a record that is still
/// good to read.
pub(crate) fn locked<T>(record: &Mutex<T>) -> MutexGuard<'_, T> {
    record.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;

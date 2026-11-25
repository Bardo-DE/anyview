//! The viewer's own services at the system's edge, beside the shared platform edge
//! (`anyview-platform`, which has single instance, the request hand-off and the thumbnail cache):
//! the media session, printing, sharing, revealing a file, choosing a file, opening a web link,
//! opening Settings at a place, window stacking, starting a program, and finding and asking
//! plugins. Each is a trait with a portable or Linux implementation (`linux`) and a fake
//! (`testing`, behind the `testing` feature). Where D-Bus is named it is here or in
//! `anyview-platform`; the directories and the session bus come in through [`SystemEnv`], which
//! holds the platform edge's `Env` and the seams the viewer adds.
//!
//! Two implementation modules. `portable` is built everywhere and calls no desktop service: the
//! platform's opener and the traits' "not available" answers. `linux` is the Linux desktop's own
//! services over D-Bus and the freedesktop formats, built on Linux with the `desktop` feature
//! (opt-in); without the feature this crate does not depend on zbus.
//!
//! Every public item is reached from this root once, except the implementations, which are
//! reached through `portable`, `linux` and `testing`.

#![warn(missing_docs)]

mod env;
mod error;
mod link;
mod media;
mod picker;
mod plugin;
mod printer;
mod reveal;
mod settings;
mod share;
mod spawn;
mod stacking;

#[cfg(all(feature = "desktop", target_os = "linux"))]
mod desktop;
#[cfg(all(feature = "desktop", target_os = "linux"))]
pub use desktop::linux;
pub mod portable;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use env::SystemEnv;
pub use error::SystemError;
pub use link::OpenLink;
pub use media::{
    Ability, Artwork, MediaControl, MediaSession, MediaState, PlaybackStatus, SeekDirection,
    TrackSerial,
};
pub use picker::{FileKinds, PickOutcome, Picker};
pub use plugin::{Discovery, PluginFacts, PluginRunner, Rejected, Timeouts, discover, discover_in};
pub use printer::{JobTitle, PrintOutcome, Printer};
pub use reveal::Reveal;
pub use settings::{OpenSettings, Opening};
pub use settings_types::target::{ExtensionId, SettingsTarget};
pub use share::{Share, ShareTarget};
pub use spawn::{Argv, ProcessSpawn, RefuseSpawn, Spawn};
pub use stacking::{Stacking, StackingOutcome, WindowStacking};

//! What every platform has: no D-Bus and no freedesktop service is called from here.
//!
//! Single instance over the per-user socket (`SingleInstance`) and the shared thumbnail cache (a
//! file layout). `linux` (feature `desktop`) replaces the single instance with the desktop's
//! own.

mod agent;
mod frame;
mod instance;
mod thumbnails;

pub use instance::SingleInstance;
pub use thumbnails::FreedesktopThumbnails;

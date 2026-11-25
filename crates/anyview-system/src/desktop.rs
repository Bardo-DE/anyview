//! The Linux desktop's own services: D-Bus (the portals, MPRIS, the file manager, Settings) and the
//! freedesktop file formats. Built with the `desktop` feature on Linux. The single instance and
//! the agent intents are `anyview-platform`'s.

mod art;
mod mpris;
mod picker;
mod portal;
mod print;
mod reveal;
mod settings;
mod share;

/// The public path of the Linux desktop's implementations, `anyview_system::linux`.
pub mod linux {
    pub use super::mpris::{MPRIS_NAME, MprisSession};
    pub use super::picker::PortalPicker;
    pub use super::print::PortalPrinter;
    pub use super::reveal::FileManagerReveal;
    pub use super::settings::SettingsApp;
    pub use super::share::MailShare;
    pub use crate::portable::{NoStacking, SystemOpen as XdgOpen};
}

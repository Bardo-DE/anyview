//! What every platform has: no D-Bus and no freedesktop service is called from here. The
//! platform's own opener for links and for showing a file in its folder, window stacking as a
//! normal window, and the abilities a platform without the desktop's services lacks, as traits that
//! say so. `linux` (feature `desktop`) replaces some of these with the desktop's own, and
//! re-exports the rest.

mod absent;
mod open;
mod stacking;

pub use absent::{NoPicker, NoPrinter, NoSettings, NoShare};
pub use open::{SystemOpen, SystemReveal};
pub use stacking::NoStacking;

//! The floating pill of controls over a stage: toolbar buttons and readouts in an OSD card, at
//! the bottom centre of the content it floats over, faded in and out by its owner. A stage too
//! narrow for it drops its lower-priority slots.

mod fit;
mod model;
mod priority;
mod view;

pub(crate) use fit::fit;
pub use model::{CapsuleSlot, LevelSlot, ScrubEvent, ScrubSlot};
pub(crate) use priority::essentials;
pub use priority::{RankedSlot, SlotPriority};
pub(crate) use view::Capsule;

/// The capsule's sheet, part of the viewer's.
pub(crate) const CSS: &str = include_str!("capsule/capsule.css");

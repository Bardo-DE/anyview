//! What a `Capsule` shows: its parts as data, left to right.

use base_ids::Fraction;
use ui_components::components::chrome::toolbar::model::ToolbarItem;
use ui_components::components::controls::scrubber_model::BufferedRange;
use ui_components::motion::spring::Millis;
use ui_core::vocab::Availability;

/// A recording's progress bar in a capsule: it fills the width the buttons leave.
#[derive(Debug, Clone, PartialEq)]
pub struct ScrubSlot {
    /// What a screen reader calls it.
    pub label: String,
    /// How far through the recording it is, in thousandths.
    pub position: Fraction,
    /// How long the recording runs, for the tooltip's time.
    pub length: Millis,
    /// The stretches already loaded.
    pub buffered: Vec<BufferedRange>,
    /// Whether it takes input.
    pub availability: Availability,
}

/// A level (volume) in a capsule: a fixed-width slider with its speaker glyph.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelSlot {
    /// What a screen reader calls it.
    pub label: String,
    /// The level, in thousandths.
    pub value: Fraction,
    /// Whether it takes input.
    pub availability: Availability,
}

/// What the capsule's scrubber reports, as the `Scrubber`'s own handlers do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrubEvent {
    /// A press began at this place.
    Start(Fraction),
    /// A drag moved to this place.
    Move(Fraction),
    /// The press ended at this place.
    End(Fraction),
    /// The drag was abandoned.
    Cancel,
    /// A key asks for this place.
    Seek(Fraction),
}

/// One part of a capsule.
#[derive(Debug, Clone, PartialEq)]
pub enum CapsuleSlot<T> {
    /// A toolbar button, or a toggle.
    Item(ToolbarItem<T>),
    /// A value shown between the buttons (a zoom level, a page number, an elapsed time), in
    /// tabular figures so the capsule does not change width as it counts.
    Readout(String),
    /// A hairline between two groups of buttons.
    Divider,
    /// A progress bar that fills the width the other slots leave (`onscrub` hears it).
    Scrub(ScrubSlot),
    /// A fixed-width level (`onlevel` hears it).
    Level(LevelSlot),
}

impl<T> CapsuleSlot<T> {
    /// The slot of a plain, enabled button.
    pub fn button(
        value: T,
        label: impl Into<String>,
        icon: ui_components::style::icon::Icon,
    ) -> Self {
        CapsuleSlot::Item(ToolbarItem::new(value, label, icon))
    }
}

//! The panel's states, tabs and the set of tabs a format has.

use base_words::Word;

/// A tab of the side panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Word)]
pub enum PanelTab {
    /// Page or frame thumbnails.
    Thumbnails,
    /// The outline, chapters or headings.
    Contents,
    /// A workbook's sheets.
    Sheets,
    /// The file's facts.
    Info,
    /// Audio, subtitle and video tracks.
    Tracks,
}

impl PanelTab {
    const fn bit(self) -> u8 {
        match self {
            PanelTab::Thumbnails => 1,
            PanelTab::Contents => 2,
            PanelTab::Info => 4,
            PanelTab::Tracks => 8,
            PanelTab::Sheets => 16,
        }
    }
}

/// The tabs a format has, possibly none. The first in declaration order is the one a bare
/// toggle opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PanelTabs(u8);

impl PanelTabs {
    /// A format with no panel.
    pub const NONE: PanelTabs = PanelTabs(0);

    /// The set of `tabs`.
    #[must_use]
    pub const fn of(tabs: &[PanelTab]) -> Self {
        let mut bits = 0;
        let mut index = 0;
        while index < tabs.len() {
            bits |= tabs[index].bit();
            index += 1;
        }
        PanelTabs(bits)
    }

    /// Whether `tab` is in the set.
    #[must_use]
    pub const fn contains(self, tab: PanelTab) -> bool {
        self.0 & tab.bit() != 0
    }

    /// The set without `tab`.
    #[must_use]
    pub const fn without(self, tab: PanelTab) -> Self {
        PanelTabs(self.0 & !tab.bit())
    }

    /// The tab to show when the panel is on `wanted`: that tab, or the first one the file has when
    /// it has no `wanted` (the person walked to a file without the thumbnails the panel was on, or
    /// the player withheld the tracks), so the panel is never an empty body under no selected tab.
    #[must_use]
    pub fn showing(self, wanted: PanelTab) -> PanelTab {
        if self.contains(wanted) {
            wanted
        } else {
            self.first().unwrap_or(wanted)
        }
    }

    /// The first tab of the set, or `None` when the format has no panel.
    #[must_use]
    pub fn first(self) -> Option<PanelTab> {
        PanelTab::ALL
            .iter()
            .copied()
            .find(|tab| self.contains(*tab))
    }
}

/// Whether the panel is open, and on which tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Panel {
    /// Not showing.
    #[default]
    Hidden,
    /// Showing `tab`.
    Shown {
        /// The tab showing.
        tab: PanelTab,
    },
}

/// What moves the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelIn {
    /// Open on the first tab, or close.
    Toggle,
    /// Show this tab, opening the panel if it is closed.
    Choose(PanelTab),
    /// Close.
    Close,
    /// The file changed, so the tabs in `PanelParams` may no longer include the shown one.
    TabsChanged,
    /// The clock; the panel keeps no timer.
    Elapsed,
}

impl From<base_machine::machine::Elapsed> for PanelIn {
    fn from(_: base_machine::machine::Elapsed) -> Self {
        PanelIn::Elapsed
    }
}

/// What the panel wants done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelOut {
    /// Show the panel on this tab.
    Show(PanelTab),
    /// Hide the panel.
    Hide,
}

/// What the open file has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PanelParams {
    /// The tabs this format offers.
    pub tabs: PanelTabs,
}

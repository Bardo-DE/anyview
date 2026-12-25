//! The root's state, inputs, outputs and parameters.

use crate::chrome::{Chrome, ChromeIn, ChromeOut, ChromeParams};
use crate::command::Command;
use crate::context::{ContextIn, ContextMenu, ContextParams};
use crate::edits::{EditRequest, Rewind};
use crate::hand::{Hand, HandIn};
use crate::keys::Press;
use crate::load::{Load, LoadIn, LoadOut, Ticket};
use crate::markup::{MarkupIn, PdfMarkup};
use crate::navigate::{Navigate, NavigateIn};
use crate::palette::{Palette, PaletteIn, PaletteOut, PaletteParams, PaletteScope};
use crate::panel::{Panel, PanelIn, PanelOut, PanelParams, PanelTab};
use crate::picture::{PictureEditIn, PictureEdits};
use crate::presentation::{Presentation, PresentationIn, PresentationOut, PresentationParams};
use crate::sheet::{Departure, Sheet, SheetIn, SheetOut, SheetParams};
use crate::stage::{Changes, Stage, StageIn, StageOut, StageParams};
use crate::trim::{MediaTrim, TrimIn};
use crate::{PlatformAbilities, SaveEnd};
use anyview_core::{FileAction, FilePath, FindOptions};

/// One window's viewer: a state per region. Regions are independent machines; what couples them
/// is in `step`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Viewer {
    /// Opening the file.
    pub load: Load,
    /// The hover chrome.
    pub chrome: Chrome,
    /// The side panel.
    pub panel: Panel,
    /// The ⌘K palette.
    pub palette: Palette,
    /// What the palette lists: the commands, or a find's hits. `Commands` while it is closed.
    pub palette_scope: PaletteScope,
    /// How the find matches, kept for the window: Match Case and Whole Words stay as the person
    /// left them from one find, and one file, to the next.
    pub find_options: FindOptions,
    /// The right-click menu.
    pub context: ContextMenu,
    /// The modal sheet.
    pub sheet: Sheet,
    /// Walking the sequence.
    pub navigate: Navigate,
    /// How the viewer is on screen.
    pub presentation: Presentation,
    /// What shows the content.
    pub stage: Stage,
    /// Whether a drag pans a picture.
    pub hand: Hand,
    /// Whether the person has sent the open file to the Trash, so that its going is expected.
    pub trashing: Trashing,
    /// Whether a file chooser has been asked for and has not answered.
    pub choosing: Choosing,
    /// Whether the person has opened or closed the side panel in this window.
    pub panel_said: PanelSay,
    /// The view the person last put the panel on: a bare toggle opens it there again.
    pub panel_last: Option<PanelTab>,
    /// What has been done to the open picture and not saved.
    pub picture: PictureEdits,
    /// The trim of the open recording: the bar while it is up, and the stretch kept once it is
    /// applied and not saved.
    pub trim: MediaTrim,
    /// What has been written on the open PDF and not saved.
    pub markup: PdfMarkup,
    /// Where the person was going when they chose to save the picture's changes first: they go
    /// when the saved file has been read again.
    pub after_save: Option<Departure>,
}

/// Whether the person has said what they want of the side panel. Until they have, a PDF or a
/// book opens it on its pages, as Preview does; once they have, the panel stays as they left it
/// from file to file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelSay {
    /// The panel is as the viewer left it: no choice yet.
    #[default]
    Unsaid,
    /// The person opened, closed or switched the panel.
    Said,
}

/// Whether the window is waiting on a file chooser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Choosing {
    /// No chooser is up.
    #[default]
    Not,
    /// A chooser was asked for; asking again would open a second one on top of it.
    Asked,
}

/// Whether the open file is on its way to the Trash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Trashing {
    /// The file is not being trashed.
    #[default]
    Not,
    /// The person confirmed Move to Trash; the file's disappearance is the answer to that, not a
    /// surprise.
    Underway,
}

impl Viewer {
    /// Whether going away from the file shown would lose changes that are not saved: a picture's
    /// edits, a PDF's fields and marks, a text's, or a table's or tree's.
    #[must_use]
    pub fn unsaved(&self) -> bool {
        let picture = (self.picture.is_edited() && matches!(self.stage, Stage::Raster(_)))
            || (self.markup.is_edited() && matches!(self.stage, Stage::Pdf(_)));
        let trim = self.trim.is_edited() && matches!(self.stage, Stage::Media(_));
        let text = self
            .stage
            .edited()
            .is_some_and(|edited| edited.changes == Changes::Unsaved);
        let data = self.stage.data_changes() == Changes::Unsaved;
        picture || trim || text || data
    }

    /// A viewer launched in `presentation` (a quick look, a window, a background session): it is
    /// so from the start, and nothing is asked of the host (it made the window that way). The
    /// window seeds the machine with it.
    #[must_use]
    pub fn launched(presentation: Presentation) -> Viewer {
        Viewer {
            presentation,
            ..Viewer::default()
        }
    }

    /// This viewer with its panel as the person left it in an earlier launch: `panel`, and `last`
    /// the view it was last on. The person has said what they want of it, so a PDF does not open
    /// it on its pages.
    #[must_use]
    pub fn with_panel(self, panel: Panel, last: Option<PanelTab>) -> Viewer {
        Viewer {
            panel,
            panel_last: last,
            panel_said: PanelSay::Said,
            ..self
        }
    }
}

/// What moves the viewer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewerIn {
    /// Open this file, leaving whatever was open. A load result for the file left behind is
    /// ignored by its ticket.
    Open(FilePath),
    /// Open this file again because it changed on disk, keeping where the person is in it: the
    /// stage stays while the new copy loads, and what shows stays until it lands.
    Reload(FilePath),
    /// The file chooser ended with these files, none when it was cancelled or could not open. A
    /// list is opened as a drop is.
    Chosen(Vec<FilePath>),
    /// Files were dropped on the window: the first one opens. A single file's folder becomes the
    /// sequence (the window lists it and answers with `Navigate(Start)`); several files are the
    /// sequence themselves.
    Dropped(Vec<FilePath>),
    /// A result of the load in flight. `LoadIn::Begin` is not sent this way; `Open` begins one.
    Load(LoadIn),
    /// The hover chrome.
    Chrome(ChromeIn),
    /// The side panel.
    Panel(PanelIn),
    /// The palette.
    Palette(PaletteIn),
    /// The context menu.
    Context(ContextIn),
    /// The sheet.
    Sheet(SheetIn),
    /// Walking the sequence.
    Navigate(NavigateIn),
    /// How the viewer is on screen.
    Presentation(PresentationIn),
    /// The stage showing the file.
    Stage(StageIn),
    /// The pan tool, or Space held for it.
    Hand(HandIn),
    /// An edit of the open picture, or the crop rectangle being moved.
    Picture(PictureEditIn),
    /// The trim bar of the open recording: a handle moved, Trim, or Cancel.
    Trim(TrimIn),
    /// A field filled or a mark made on the open PDF.
    Markup(MarkupIn),
    /// Run a command from a control the window drew (a capsule button): the same thing the
    /// palette runs for the row it picked.
    Run(Command),
    /// A key press, routed by `route`.
    Key(Press),
    /// The person closed the window with its frame's button or the compositor's control: it
    /// leaves as ⌘W leaves, asking first what to do with changes that are not saved. A request
    /// made while that question is already up changes nothing.
    CloseRequested,
    /// The host's save of the edited text ended like this.
    Saved(SaveEnd),
    /// The time `wake()` named has come.
    Elapsed,
}

impl From<base_machine::machine::Elapsed> for ViewerIn {
    fn from(_: base_machine::machine::Elapsed) -> Self {
        ViewerIn::Elapsed
    }
}

/// What the viewer wants done: its regions' outputs, lifted, and what only the root decides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewerOut {
    /// Sniff this file for this load.
    Probe {
        /// The load that asked.
        ticket: Ticket,
        /// The file to sniff.
        path: FilePath,
    },
    /// Sniff this file again for this load, leaving what shows in place until the result lands.
    Reload {
        /// The load that asked.
        ticket: Ticket,
        /// The file to sniff.
        path: FilePath,
    },
    /// List the files beside this one for the sequence: the answer is `Navigate(Start)`, or
    /// nothing when the folder cannot be read.
    ListFolder(FilePath),
    /// From the load, except its probe (above).
    Load(LoadOut),
    /// From the chrome.
    Chrome(ChromeOut),
    /// From the panel.
    Panel(PanelOut),
    /// The person opened, closed or switched the panel: it is now `panel`, and `last` is the view
    /// it was last on. The window keeps this for the next launch; the file changing under the
    /// panel (`PanelIn::TabsChanged`) is not the person's word and does not come here.
    PanelSaid {
        /// Whether the panel is open, and on which view.
        panel: Panel,
        /// The view the person last put it on.
        last: Option<PanelTab>,
    },
    /// From the palette, except what it ran (it is dispatched, not forwarded).
    Palette(PaletteOut),
    /// From the sheet.
    Sheet(SheetOut),
    /// Load the neighbours of the open file; the file the walk moved onto is opened by `Probe`.
    Preload(anyview_core::Neighbours),
    /// From the presentation.
    Presentation(PresentationOut),
    /// From the stage.
    Stage(StageOut),
    /// Do this to the open file: an action that has nothing for the viewer to decide.
    Run(FileAction),
    /// Save the open file in place with this change.
    Edit(EditRequest),
    /// Take back the last edit of the open file, or do it again.
    Rewind(Rewind),
    /// List the kept versions of the open file: the answer is `Sheet(OpenRevert)`.
    ListVersions,
    /// Ask for a new name for the open file: the answer is `Sheet(AskRename)`, starting from the
    /// current name.
    NameRename,
    /// Propose a name for a copy of the open file: the answer is `Sheet(AskSaveCopy)`.
    NameCopy,
    /// Choose another file to open.
    PickFile,
    /// Close the window.
    CloseWindow,
    /// Esc had nothing left to undo in a pane: the keyboard goes back to the host. A pane is
    /// never closed by a key.
    Unfocus,
}

/// Everything the regions read besides their inputs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct ViewerParams {
    /// The chrome's timing.
    pub chrome: ChromeParams,
    /// The tabs the open file has.
    pub panel: PanelParams,
    /// The palette's ranked rows for its query.
    pub palette: PaletteParams,
    /// The rows of the context menu.
    pub context: ContextParams,
    /// Whether the open file is media.
    pub presentation: PresentationParams,
    /// What the sheets open on.
    pub sheet: SheetParams,
    /// What the stages need from the view and settings.
    pub stage: StageParams,
    /// The file actions the open file offers, whatever the palette's query: the ones a key may
    /// run.
    pub files: Vec<FileAction>,
    /// What the platform can do: Open is bound only when it has a file chooser.
    pub platform: PlatformAbilities,
}

impl ViewerParams {
    /// These parameters with the chrome timed by `chrome`.
    #[must_use]
    pub fn with_chrome(self, chrome: ChromeParams) -> Self {
        ViewerParams { chrome, ..self }
    }

    /// These parameters with the open file having the tabs of `panel`.
    #[must_use]
    pub fn with_panel(self, panel: PanelParams) -> Self {
        ViewerParams { panel, ..self }
    }

    /// These parameters with the palette's rows of `palette`.
    #[must_use]
    pub fn with_palette(self, palette: PaletteParams) -> Self {
        ViewerParams { palette, ..self }
    }

    /// These parameters with the context menu's rows of `context`.
    #[must_use]
    pub fn with_context(self, context: ContextParams) -> Self {
        ViewerParams { context, ..self }
    }

    /// These parameters with `presentation` for what the open file is.
    #[must_use]
    pub fn with_presentation(self, presentation: PresentationParams) -> Self {
        ViewerParams {
            presentation,
            ..self
        }
    }

    /// These parameters with the sheets opening on `sheet`.
    #[must_use]
    pub fn with_sheet(self, sheet: SheetParams) -> Self {
        ViewerParams { sheet, ..self }
    }

    /// These parameters with the stages reading `stage`.
    #[must_use]
    pub fn with_stage(self, stage: StageParams) -> Self {
        ViewerParams { stage, ..self }
    }

    /// These parameters with `files` as the file actions the open file offers.
    #[must_use]
    pub fn with_files(self, files: Vec<FileAction>) -> Self {
        ViewerParams { files, ..self }
    }

    /// These parameters with the platform able to do `platform`.
    #[must_use]
    pub fn with_platform(self, platform: PlatformAbilities) -> Self {
        ViewerParams { platform, ..self }
    }
}

//! The sheet's states, inputs and outputs.

use super::departure::Departure;
use super::draft::{ExportDraft, ExportKindPick};
use super::facts::ExportFacts;
use super::helper::{HelperEnd, HelperPhase};
use super::offer::MediaOffer;
use super::option::{ExportOption, PageSpan};
use super::picture::{PictureSheet, PictureSheetIn, PictureSheetOut};
use super::versions::{VersionKey, VersionList};
use crate::edits::{EditCaution, EditOffer, EditRequest};
use crate::keys::{Act, Press};
use crate::typed::TypedText;
use anyview_core::{Fact, FileAction, Helper};
use ui_core::vocab::ShortcutKey;

/// What opening a sheet reads besides its input: what the host can write.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SheetParams {
    /// The media exports on offer for the open recording.
    pub media: MediaOffer,
    /// What an edit of the open file costs.
    pub edit: EditOffer,
    /// What the open file is, for the options the export sheet offers.
    pub export: ExportFacts,
}

/// Which sheet is up, with what it holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Sheet {
    /// None.
    #[default]
    Closed,
    /// Choosing an export: the draft, and which pages the page choice stands for.
    Export {
        /// The export being chosen.
        draft: ExportDraft,
        /// Which pages the page choice stands for.
        span: PageSpan,
    },
    /// An export or a trim the viewer cannot offer: the row says which package adds it.
    Unavailable {
        /// What it needs that the viewer lacks.
        needs: Fact,
        /// The tool to offer to install for it, when the host can.
        helper: Option<Helper>,
        /// What the person asked for, which the sheet words.
        wanted: Wanted,
    },
    /// Asking before the file goes to the trash.
    ConfirmTrash,
    /// Asking before an edit that loses something is saved.
    ConfirmEdit {
        /// The edit waiting on the answer.
        request: EditRequest,
        /// What the edit would lose.
        caution: EditCaution,
    },
    /// Typing a new name.
    Rename {
        /// The name typed so far.
        name: TypedText,
    },
    /// Typing the name of a copy to save beside the file, or a path to save it at.
    SaveCopy {
        /// The name or path typed so far.
        name: TypedText,
    },
    /// Choosing which kept version of the file to go back to, the newest picked to begin with.
    Revert {
        /// The kept versions to choose from.
        versions: VersionList,
        /// The version picked now.
        chosen: VersionKey,
    },
    /// The file has no kept version to go back to.
    NoVersions,
    /// Asking to install a tool the open file needs, and then following the install.
    Helper {
        /// The tool to install.
        helper: Helper,
        /// How far the install has got.
        phase: HelperPhase,
    },
    /// Editing a picture: its new size.
    Picture(PictureSheet),
    /// Asking what to do with changes that are not saved before going where the person asked.
    Unsaved(Departure),
    /// Asking before the edited text replaces what another program wrote in the file.
    ConfirmReplace,
}

/// What a person asked for that a missing package would do, for the sheet that names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Wanted {
    /// An export of the recording.
    Export,
    /// A trim of the recording.
    Trim,
}

/// What moves the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetIn {
    /// Open the export sheet on this draft (the default of the file's format).
    OpenExport(ExportDraft),
    /// Open the sheet that says what was asked for cannot be done yet and which package adds it.
    OpenUnavailable(Fact, Option<Helper>, Wanted),
    /// Ask whether to trash the file.
    AskTrash,
    /// Ask whether to go ahead with an edit that loses this.
    AskEdit(EditRequest, EditCaution),
    /// Ask for a new name, starting from the current one.
    AskRename(TypedText),
    /// Ask for the name of a copy, starting from this one.
    AskSaveCopy(TypedText),
    /// Open the sheet that lists the kept versions of the file; none opens the sheet that says
    /// there are none.
    OpenRevert(Option<VersionList>),
    /// Ask whether to install this tool, which the open file needs.
    OfferHelper(Helper),
    /// Open a sheet of editing a picture.
    AskPicture(PictureSheet),
    /// The open sheet of editing a picture changed.
    Picture(PictureSheetIn),
    /// Ask what to do with changes that are not saved before going to this departure.
    AskUnsaved(Departure),
    /// Ask whether to replace what another program wrote with the edited text.
    AskReplace,
    /// Don't Save: leave the changes behind.
    Discard,
    /// Asking the system to install this tool ended like this.
    HelperEnded(Helper, HelperEnd),
    /// The list chose a version.
    PickVersion(VersionKey),
    /// A row of the format list was chosen.
    PickKind(ExportKindPick),
    /// An option of the export changed; the draft must stay in its format.
    Change(ExportDraft),
    /// One option of the export changed: the sheet checks it against the draft and the file.
    Tune(ExportOption),
    /// The name field now holds this text.
    Typed(TypedText),
    /// The sheet's default button.
    Confirm,
    /// Esc or Cancel.
    Cancel,
    /// The clock; a sheet keeps no timer.
    Elapsed,
}

impl From<base_machine::machine::Elapsed> for SheetIn {
    fn from(_: base_machine::machine::Elapsed) -> Self {
        SheetIn::Elapsed
    }
}

impl SheetIn {
    /// What a press means to an open sheet: Enter confirms and Esc cancels, and Duplicate's chord
    /// (⌘D) is Don't Save in the question about unsaved changes, as in a Mac's dialogs. Every other
    /// press means nothing to the sheet, and it keeps them from the content behind it.
    #[must_use]
    pub fn from_press(press: &Press) -> Option<SheetIn> {
        match press {
            Press::Key(shortcut) => match shortcut.keys().as_slice() {
                [ShortcutKey::Enter] => Some(SheetIn::Confirm),
                [ShortcutKey::Escape] => Some(SheetIn::Cancel),
                _ => None,
            },
            Press::Act(Act::File(FileAction::Duplicate)) => Some(SheetIn::Discard),
            Press::Act(_) => None,
        }
    }
}

/// What the sheet wants done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetOut {
    /// Show the sheet.
    Opened,
    /// Hide the sheet.
    Closed,
    /// Write this export.
    Export(ExportDraft),
    /// Move the file to the trash.
    Trash,
    /// Save this edit in place.
    Edit(EditRequest),
    /// Rename the file to this.
    Rename(TypedText),
    /// Write a copy of the file under this name.
    SaveCopy(TypedText),
    /// Put this kept version back as the file.
    Revert(VersionKey),
    /// Install this tool; the answer is `HelperEnded`.
    Provide(Helper),
    /// Open the file again: a tool it needed is installed.
    Reopen,
    /// A sheet of editing a picture was answered.
    Picture(PictureSheetOut),
    /// Save the changes, then go on to the departure.
    Save(Departure),
    /// Let the changes go, and go on to the departure.
    Discard(Departure),
    /// Write the edited text over the file, replacing another program's changes.
    Replace,
}

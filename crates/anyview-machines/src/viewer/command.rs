//! What a palette row does: the root decides which region a command belongs to.

use super::departure::{leaving, save_text};
use super::markup::markup_command;
use super::model::{Viewer, ViewerOut, ViewerParams};
use super::picture::{adjust_size, picture, save};
use super::region::{Step, presentation, sheet, stage};
use crate::command::{Command, FindOption, PictureCommand, StageCommand};
use crate::edits::{EditOffer, EditRequest};
use crate::hand::HandIn;
use crate::panel::PanelIn;
use crate::picture::PictureEditIn;
use crate::presentation::{Presentation, PresentationIn};
use crate::sheet::{Departure, ExportDraft, ExportFamily, SheetIn, Wanted};
use crate::stage::{Stage, StageIn, TextIn};
use anyview_core::{Axis, Edit, FileAction, QuarterTurn};
use base_machine::time::stamp::Stamp;

pub(super) fn run(viewer: Viewer, command: Command, at: Stamp, params: &ViewerParams) -> Step {
    match command {
        // Finding is the palette's: the Find button and the Find row open it as a find.
        Command::Stage(StageCommand::Find) => super::find::open_find(viewer, at, params),
        // Done with changes unsaved asks first; Save over another program's changes asks too.
        Command::Stage(StageCommand::Done) => leaving(viewer, Departure::Finish, at, params),
        Command::Stage(StageCommand::Save) => save_text(viewer, at, params),
        Command::Stage(command) => run_stage(viewer, command, at, params),
        Command::File(action) => file_action(viewer, action, at, params),
        Command::UseTool(tool) => (super::step::hand(viewer, HandIn::Use(tool)), vec![]),
        Command::Picture(PictureCommand::AdjustSize) => adjust_size(viewer, at, params),
        Command::Picture(PictureCommand::Save) => save(viewer, at, params),
        Command::Markup(command) => markup_command(viewer, command, at, params),
        Command::FindHit(hit) => match viewer.stage.hit_input(hit) {
            Some(input) => stage(viewer, input, at, params),
            None => (viewer, vec![]),
        },
        // The palette lists every hit and stays open; the row never reaches the viewer.
        Command::ShowAllHits => (viewer, vec![]),
        Command::FindOption(option) => find_option(viewer, option, at, params),
        Command::ShowView(view) => {
            let other = match &viewer.stage {
                Stage::Text(text) => text.place().view != view,
                Stage::NoStage
                | Stage::Raster(_)
                | Stage::Pdf(_)
                | Stage::Media(_)
                | Stage::Table(_)
                | Stage::Tree(_) => false,
            };
            if other {
                stage(viewer, StageIn::Text(TextIn::ToggleSource), at, params)
            } else {
                (viewer, vec![])
            }
        }
        Command::OpenFile => super::opening::choose(viewer),
        Command::ToggleSidebar => super::region::panel(viewer, PanelIn::Toggle, at, params),
        Command::Install(helper) => sheet(viewer, SheetIn::OfferHelper(helper), at, params),
    }
}

/// A find option switched: the window keeps it from now on, and the find that is up searches
/// again with it.
fn find_option(viewer: Viewer, option: FindOption, at: Stamp, params: &ViewerParams) -> Step {
    let viewer = Viewer {
        find_options: option.toggled(viewer.find_options),
        ..viewer
    };
    let asked = viewer.stage.find_state().map(|(query, _)| query.clone());
    match asked {
        Some(query) => super::find::searched(viewer, &query, at, params),
        None => (viewer, vec![]),
    }
}

/// `command` as the stage that is showing makes of it, if it has it.
pub(super) fn run_stage(
    viewer: Viewer,
    command: StageCommand,
    at: Stamp,
    params: &ViewerParams,
) -> Step {
    match viewer.stage.input_for(command, &params.stage) {
        Some(input) => stage(viewer, input, at, params),
        None => (viewer, vec![]),
    }
}

/// The export sheet for what the stage shows. A recording's depends on what is installed: with
/// nothing on offer the sheet says which package adds the exports.
pub(super) fn export(viewer: Viewer, at: Stamp, params: &ViewerParams) -> Step {
    let opening = match viewer.stage.abilities().export {
        None => None,
        Some(ExportFamily::Media) => {
            let offer = &params.sheet.media;
            match (offer.first(), offer.needs()) {
                (Some(choice), _) => Some(SheetIn::OpenExport(ExportDraft::Media(choice))),
                (None, Some(needs)) => Some(SheetIn::OpenUnavailable(
                    needs.clone(),
                    offer.helper(),
                    Wanted::Export,
                )),
                (None, None) => None,
            }
        }
        Some(family) => ExportDraft::first_of(family).map(SheetIn::OpenExport),
    };
    match opening {
        Some(input) => sheet(viewer, input, at, params),
        None => (viewer, vec![]),
    }
}

/// Export and Convert To, trash, the mini window, the sheets of Rename, Save a Copy and Revert To and the edits are the
/// viewer's own to start; every other action is the edge's.
fn file_action(viewer: Viewer, action: FileAction, at: Stamp, params: &ViewerParams) -> Step {
    let handed_over = |viewer: Viewer| (viewer, vec![ViewerOut::Run(action)]);
    // A pane has no sheets and changes nothing itself: the host carries out, or declines, every
    // action on the file. (The mini window is not a thing a pane becomes.)
    if viewer.presentation == Presentation::Pane && action != FileAction::PlayInMiniWindow {
        return handed_over(viewer);
    }
    match action {
        // Converting is exporting: the export dialog is where the format is chosen.
        FileAction::Export | FileAction::ConvertTo => export(viewer, at, params),
        FileAction::Rename => (viewer, vec![ViewerOut::NameRename]),
        FileAction::MoveToTrash => sheet(viewer, SheetIn::AskTrash, at, params),
        FileAction::PlayInMiniWindow => presentation(viewer, PresentationIn::ToMini, at, params),
        FileAction::SaveCopy => (viewer, vec![ViewerOut::NameCopy]),
        FileAction::RevertTo => (viewer, vec![ViewerOut::ListVersions]),
        FileAction::Trim => super::trim::begin(viewer, at, params),
        FileAction::RotateLeft => edit(
            viewer,
            Edit::Rotate(QuarterTurn::ThreeQuarter),
            action,
            at,
            params,
        ),
        FileAction::RotateRight => edit(
            viewer,
            Edit::Rotate(QuarterTurn::Quarter),
            action,
            at,
            params,
        ),
        FileAction::FlipHorizontal => {
            edit(viewer, Edit::Flip(Axis::Horizontal), action, at, params)
        }
        FileAction::FlipVertical => edit(viewer, Edit::Flip(Axis::Vertical), action, at, params),
        FileAction::Open
        | FileAction::RevealInFolder
        | FileAction::CopyFile
        | FileAction::CopyPath
        | FileAction::Share
        | FileAction::Duplicate
        | FileAction::Print
        | FileAction::PlayInBackground => handed_over(viewer),
    }
}

/// An edit of what the stage shows: a picture's, or a PDF's page the person is on. Anything else
/// has no such edit, and the host says so. An edit that loses something is asked about first, and
/// one the file cannot take at all does nothing.
fn edit(viewer: Viewer, edit: Edit, action: FileAction, at: Stamp, params: &ViewerParams) -> Step {
    // A picture's edits wait in the viewer until the person saves them.
    if matches!(viewer.stage, Stage::Raster(_)) {
        return picture_edit(viewer, edit, at, params);
    }
    let asked = match &viewer.stage {
        Stage::Pdf(stage) => Some(EditRequest::on_page(edit, stage.place().page)),
        Stage::NoStage
        | Stage::Raster(_)
        | Stage::Media(_)
        | Stage::Text(_)
        | Stage::Table(_)
        | Stage::Tree(_) => None,
    };
    match (asked, params.sheet.edit) {
        (Some(_), EditOffer::Withheld | EditOffer::Copies(_)) => (viewer, vec![]),
        (Some(request), EditOffer::Asks(caution)) => {
            sheet(viewer, SheetIn::AskEdit(request, caution), at, params)
        }
        (Some(request), EditOffer::Plain) => (viewer, vec![ViewerOut::Edit(request)]),
        (None, _) => (viewer, vec![ViewerOut::Run(action)]),
    }
}

/// A turn or a mirror of the picture: it is part of what is shown now and saved with ⌘S.
fn picture_edit(viewer: Viewer, edit: Edit, at: Stamp, params: &ViewerParams) -> Step {
    let input = match edit {
        Edit::Rotate(turn) => PictureEditIn::Turn(turn),
        Edit::Flip(axis) => PictureEditIn::Flip(axis),
        Edit::DeletePages(_)
        | Edit::MovePage { .. }
        | Edit::Adjust(_)
        | Edit::Trim(_)
        | Edit::Markup => {
            return (viewer, vec![]);
        }
    };
    picture(viewer, input, at, params)
}

//! The viewer's side of editing a picture: the edits stepped, and what they change in other
//! regions (the picture fits the window again, the crop tool puts itself away), saving them, and
//! the question asked when the person is about to leave a picture with changes that are not saved.

use super::command::export;
use super::departure::{discard, leave, save_open};
use super::model::{Viewer, ViewerOut, ViewerParams};
use super::region::{Step, sheet, stage};
use crate::context::ContextMenu;
use crate::edits::{EditOffer, EditRequest};
use crate::hand::{Hand, Tool};
use crate::palette::Palette;
use crate::picture::PictureEditIn;
use crate::sheet::{
    ExportDraft, PictureSheet, PictureSheetOut, ResizeDraft, Sheet, SheetIn, SheetOut,
};
use crate::stage::{RasterIn, Stage, StageIn};
use crate::trim::MediaTrim;
use anyview_core::{DocPoint, Edit, RasterExport, RasterTarget, Zoom};
use base_machine::time::stamp::Stamp;
use ui_core::vocab::ShortcutKey;

/// An input of the picture edits. When the file has been read again after a save, where the
/// person was going when they chose to save first is where they go now.
pub(super) fn picture_in(
    viewer: Viewer,
    input: PictureEditIn,
    at: Stamp,
    params: &ViewerParams,
) -> Step {
    let mut viewer = viewer;
    let landed = matches!(input, PictureEditIn::Landed { .. });
    let going = if landed {
        // Whatever was trimmed of the last recording is gone with it (or was just saved into
        // this one).
        viewer.trim = MediaTrim::default();
        viewer.after_save.take()
    } else {
        // Any other edit is the person carrying on with the picture, not waiting on a save.
        viewer.after_save = None;
        None
    };
    let (viewer, mut outs) = picture(viewer, input, at, params);
    match going {
        Some(departure) => {
            let (viewer, more) = leave(viewer, departure, at, params);
            outs.extend(more);
            (viewer, outs)
        }
        None => (viewer, outs),
    }
}

/// The edits stepped on `input`. A change to what is shown (a turn, a mirror, a cut, taking one
/// back) fits the picture to the window again, since the place the person was zoomed to was in the
/// picture as it was; a cut or a cancel puts the crop tool away.
pub(super) fn picture(
    viewer: Viewer,
    input: PictureEditIn,
    at: Stamp,
    params: &ViewerParams,
) -> Step {
    let before = viewer.picture.adjust();
    let was_cropping = viewer.picture.is_cropping();
    let picture = viewer.picture.clone().step(input);
    let moved = picture.adjust() != before;
    let hand = if was_cropping && !picture.is_cropping() && viewer.hand.tool == Tool::Crop {
        Hand {
            tool: Tool::Pan,
            ..viewer.hand
        }
    } else {
        viewer.hand
    };
    let viewer = Viewer {
        picture,
        hand,
        ..viewer
    };
    if moved {
        stage(
            viewer,
            StageIn::Raster(RasterIn::SetZoom {
                zoom: Zoom::Fit,
                at: DocPoint::default(),
            }),
            at,
            params,
        )
    } else {
        (viewer, Vec::new())
    }
}

/// The crop tool and the crop rectangle agree: the tool being Crop on a picture is the rectangle
/// being up, whichever of them moved.
pub(super) fn crop_synced(viewer: Viewer) -> Viewer {
    let wants = viewer.hand.tool == Tool::Crop && matches!(viewer.stage, Stage::Raster(_));
    match (wants, viewer.picture.is_cropping()) {
        (true, false) => Viewer {
            picture: viewer.picture.clone().step(PictureEditIn::CropOn),
            ..viewer
        },
        (false, true) => Viewer {
            picture: viewer.picture.clone().step(PictureEditIn::CropOff),
            ..viewer
        },
        (true, true) | (false, false) => viewer,
    }
}

/// What Enter and Esc mean while the crop rectangle is up and nothing else has the keys.
pub(super) fn crop_key(viewer: &Viewer, keys: &[ShortcutKey]) -> Option<PictureEditIn> {
    let free = matches!(viewer.sheet, Sheet::Closed)
        && matches!(viewer.palette, Palette::Closed)
        && matches!(viewer.context, ContextMenu::Closed);
    if !free || !viewer.picture.is_cropping() {
        return None;
    }
    match keys {
        [ShortcutKey::Enter] => Some(PictureEditIn::Apply),
        [ShortcutKey::Escape] => Some(PictureEditIn::CropOff),
        _ => None,
    }
}

/// ⌘S: the changes are written into the file. A picture whose file cannot take them is written
/// as a copy beside it, as Preview and Loupe do, and one with nothing to save does nothing (a
/// picture that cannot be written offers the Export dialog instead). A save that loses something is
/// asked about first.
pub(super) fn save(viewer: Viewer, at: Stamp, params: &ViewerParams) -> Step {
    if !matches!(viewer.stage, Stage::Raster(_)) {
        return (viewer, Vec::new());
    }
    if !viewer.picture.is_edited() {
        let in_place = matches!(params.sheet.edit, EditOffer::Plain | EditOffer::Asks(_));
        return if viewer.picture.can_edit() && in_place {
            (viewer, Vec::new())
        } else {
            export(viewer, at, params)
        };
    }
    let request = EditRequest::of_picture(Edit::Adjust(viewer.picture.adjust()));
    match params.sheet.edit {
        EditOffer::Plain => (viewer, vec![ViewerOut::Edit(request)]),
        EditOffer::Asks(caution) => sheet(viewer, SheetIn::AskEdit(request, caution), at, params),
        EditOffer::Copies(target) => copy(viewer, target, at, params),
        EditOffer::Withheld => export(viewer, at, params),
    }
}

/// The picture as changed, written as a copy beside its file in `target`. The file itself is as it
/// was, so the changes are let go once the copy is asked for: the person is on the picture they
/// opened, and the copy is what holds the changes.
fn copy(viewer: Viewer, target: RasterTarget, at: Stamp, params: &ViewerParams) -> Step {
    let made = ExportDraft::Raster(RasterExport::Adjusted(target, viewer.picture.adjust()));
    let (viewer, mut outs) = picture(viewer, PictureEditIn::Discard, at, params);
    outs.insert(0, ViewerOut::Sheet(SheetOut::Export(made)));
    (viewer, outs)
}

/// Adjust Size…: the sheet that chooses the picture's new size, starting from the size it has.
pub(super) fn adjust_size(viewer: Viewer, at: Stamp, params: &ViewerParams) -> Step {
    match viewer.picture.result_size() {
        Some(size) if viewer.picture.can_edit() => sheet(
            viewer,
            SheetIn::AskPicture(PictureSheet::Resize(ResizeDraft::of(size))),
            at,
            params,
        ),
        Some(_) | None => (viewer, Vec::new()),
    }
}

/// A sheet of editing a picture was answered: a new size is applied, Save writes the changes (and
/// the person goes on once the saved file has been read again), Don't Save lets them go and goes
/// on at once.
pub(super) fn answered(
    viewer: Viewer,
    outs: Vec<ViewerOut>,
    at: Stamp,
    params: &ViewerParams,
) -> Step {
    let answers: Vec<SheetOut> = outs
        .iter()
        .filter_map(|out| match out {
            ViewerOut::Sheet(
                answer @ (SheetOut::Picture(_) | SheetOut::Save(_) | SheetOut::Discard(_)),
            ) => Some(answer.clone()),
            ViewerOut::Sheet(
                SheetOut::Opened
                | SheetOut::Closed
                | SheetOut::Export(_)
                | SheetOut::Trash
                | SheetOut::Edit(_)
                | SheetOut::Rename(_)
                | SheetOut::SaveCopy(_)
                | SheetOut::Revert(_)
                | SheetOut::Provide(_)
                | SheetOut::Reopen
                | SheetOut::Replace,
            )
            | ViewerOut::Probe { .. }
            | ViewerOut::Reload { .. }
            | ViewerOut::ListFolder(_)
            | ViewerOut::Load(_)
            | ViewerOut::Chrome(_)
            | ViewerOut::Panel(_)
            | ViewerOut::PanelSaid { .. }
            | ViewerOut::Palette(_)
            | ViewerOut::Preload(_)
            | ViewerOut::Presentation(_)
            | ViewerOut::Stage(_)
            | ViewerOut::Run(_)
            | ViewerOut::Edit(_)
            | ViewerOut::Rewind(_)
            | ViewerOut::ListVersions
            | ViewerOut::NameRename
            | ViewerOut::NameCopy
            | ViewerOut::PickFile
            | ViewerOut::CloseWindow
            | ViewerOut::Unfocus => None,
        })
        .collect();
    let mut state = (viewer, outs);
    for answer in answers {
        let (viewer, mut outs) = state;
        let (viewer, more) = match answer {
            SheetOut::Picture(PictureSheetOut::Resize(size)) => {
                picture(viewer, PictureEditIn::Resize(size), at, params)
            }
            SheetOut::Save(then) => {
                let (viewer, more) = save_open(viewer, at, params);
                // A copy is written beside the file, which is not read again: the person stays
                // with the picture and is told where the copy is, and nothing waits for a reload.
                let copied = more
                    .iter()
                    .any(|out| matches!(out, ViewerOut::Sheet(SheetOut::Export(_))));
                (
                    Viewer {
                        after_save: (!copied).then_some(then),
                        ..viewer
                    },
                    more,
                )
            }
            SheetOut::Discard(then) => {
                let (viewer, mut first) = discard(viewer, at, params);
                let (viewer, second) = leave(viewer, then, at, params);
                first.extend(second);
                (viewer, first)
            }
            SheetOut::Opened
            | SheetOut::Closed
            | SheetOut::Export(_)
            | SheetOut::Trash
            | SheetOut::Edit(_)
            | SheetOut::Rename(_)
            | SheetOut::SaveCopy(_)
            | SheetOut::Revert(_)
            | SheetOut::Provide(_)
            | SheetOut::Reopen
            | SheetOut::Replace => (viewer, Vec::new()),
        };
        outs.extend(more);
        state = (viewer, outs);
    }
    state
}

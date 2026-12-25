//! The chrome's pins that follow from the other regions: a menu, the palette or a sheet open, media
//! paused.
//! The pointer and keyboard-focus pins come from the view directly.

use super::model::{Viewer, ViewerParams};
use super::region::{Step, chrome};
use crate::chrome::{ChromeIn, PinReason};
use crate::context::ContextMenu;
use crate::palette::Palette;
use crate::sheet::Sheet;
use crate::stage::{MediaStage, Stage};
use base_machine::time::stamp::Stamp;
use base_words::Word;

/// Whether a reason to hold the chrome follows from the regions' states.
fn derived(viewer: &Viewer, reason: PinReason) -> bool {
    match reason {
        PinReason::MenuOpen => {
            let palette = match viewer.palette {
                Palette::Open { .. } => true,
                Palette::Closed => false,
            };
            let sheet = match viewer.sheet {
                Sheet::Export { .. }
                | Sheet::Unavailable { .. }
                | Sheet::ConfirmTrash
                | Sheet::ConfirmEdit { .. }
                | Sheet::Rename { .. }
                | Sheet::SaveCopy { .. }
                | Sheet::Revert { .. }
                | Sheet::NoVersions
                | Sheet::Helper { .. }
                | Sheet::Picture(_)
                | Sheet::Unsaved(_)
                | Sheet::ConfirmReplace => true,
                Sheet::Closed => false,
            };
            let context = match viewer.context {
                ContextMenu::Open { .. } => true,
                ContextMenu::Closed => false,
            };
            palette || sheet || context
        }
        PinReason::MediaPaused => matches!(viewer.stage, Stage::Media(MediaStage::Paused { .. })),
        PinReason::PointerOverCapsule | PinReason::KeyboardFocus => false,
    }
}

/// The reasons the regions hold the chrome for right now.
pub(super) fn wanted(viewer: &Viewer) -> Vec<PinReason> {
    PinReason::ALL
        .iter()
        .copied()
        .filter(|reason| derived(viewer, *reason))
        .collect()
}

/// The chrome told about every reason that began or ended between `before` and now.
pub(super) fn synced(
    viewer: Viewer,
    before: &[PinReason],
    at: Stamp,
    params: &ViewerParams,
) -> Step {
    let now = wanted(&viewer);
    let began = now.iter().filter(|reason| !before.contains(reason));
    let ended = before.iter().filter(|reason| !now.contains(reason));
    let changes: Vec<ChromeIn> = began
        .map(|reason| ChromeIn::Pin(*reason))
        .chain(ended.map(|reason| ChromeIn::Unpin(*reason)))
        .collect();
    changes
        .into_iter()
        .fold((viewer, vec![]), |(viewer, mut outs), change| {
            let (viewer, more) = chrome(viewer, change, at, params);
            outs.extend(more);
            (viewer, outs)
        })
}

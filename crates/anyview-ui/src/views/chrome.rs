//! The chrome that comes and goes: the titlebar across the top and the capsule at the bottom, both
//! shown while the chrome machine says so. The machine decides when (the pointer moved, idle for
//! `hide_after`, a menu open); the views carry the fade out with `ui-motion`'s presence and tell
//! the machine where the pointer is.

use crate::Command;
use base_ids::Fraction;
use dioxus::prelude::*;
use ui_components::components::chrome::capsule::model::ScrubEvent;
use ui_components::components::chrome::capsule::priority::RankedSlot;
use ui_components::components::chrome::capsule::view::Capsule;
use ui_components::components::chrome::titlebar_parts::TitleParts;
use ui_components::components::chrome::window_frame::{TitleRoom, WindowTitlebar};
use ui_components::prelude::{Material, Surface};
use ui_core::vocab::shown_word;

/// How much of the titlebar the family's mode control takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum BarRoom {
    /// The title is centred and the control sits right of it.
    #[default]
    Roomy,
    /// The window is narrow: the title ends before the control.
    Tight,
    /// The window has no room for the control; it is not drawn.
    Bare,
}

impl BarRoom {
    /// Where the title sits: beside the mode control when it takes the right of the bar, else
    /// centred.
    fn title_room(self) -> TitleRoom {
        match self {
            BarRoom::Tight => TitleRoom::Beside,
            BarRoom::Roomy | BarRoom::Bare => TitleRoom::Centred,
        }
    }
}

/// The titlebar: the window's title and lights on the bar material, over the top of the content.
/// It takes no pointer while it is hidden, so it never blocks the content under it.
#[component]
pub(super) fn Titlebar(
    title: String,
    #[props(default)] room: BarRoom,
    shown: bool,
    leading: Option<Element>,
    trailing: Option<Element>,
    #[props(default)] edited: bool,
    onpointerenter: EventHandler<()>,
    onpointerleave: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: "viewer-titlebar",
            "data-shown": shown_word(shown),
            onpointerenter: move |_| onpointerenter.call(()),
            onpointerleave: move |_| onpointerleave.call(()),
            Surface { material: Material::Bar,
                WindowTitlebar {
                    title,
                    parts: TitleParts {
                        edited,
                        ..TitleParts::default()
                    },
                    lights: true,
                    title_room: room.title_room(),
                    // The sidebar's button, after the lights.
                    leading,
                    // The family's mode controls (Select | Pan) are part of the bar.
                    trailing,
                }
            }
        }
    }
}

/// The capsule of the open file's controls.
#[component]
pub(super) fn Controls(
    slots: Vec<RankedSlot<Command>>,
    shown: bool,
    onpick: EventHandler<Command>,
    onscrub: EventHandler<ScrubEvent>,
    onlevel: EventHandler<Fraction>,
    onpointerenter: EventHandler<()>,
    onpointerleave: EventHandler<()>,
) -> Element {
    rsx! {
        Capsule::<Command> {
            label: "Controls",
            slots,
            shown,
            onpick,
            onscrub,
            onlevel,
            onpointerenter,
            onpointerleave,
        }
    }
}

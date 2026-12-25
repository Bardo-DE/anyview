//! The capsule's component: a card in the Osd material, bottom centre of its parent, whose buttons are toolbar
//! buttons and whose readouts are text. The owner decides when it shows.
//!
//! Its parent is a box with a size and `position:relative`, since Blitz places an absolutely
//! positioned scope against its parent, not its nearest positioned ancestor.

use super::fit::fit;
use super::model::{CapsuleSlot, LevelSlot, ScrubEvent, ScrubSlot};
use super::priority::RankedSlot;
use base_ids::Fraction;
use base_words::Word;
use dioxus::prelude::*;
use ui_components::components::chrome::toolbar::model::ToolbarItem;
use ui_components::components::content::icon_source::IconSource;
use ui_components::components::content::level_glyph::vocab::LevelGlyph;
use ui_components::components::controls::button::Button;
use ui_components::components::controls::button_model::{Bezel, ImagePosition};
use ui_components::components::controls::scrubber::Scrubber;
use ui_components::components::controls::slider::Slider;
use ui_components::components::controls::slider_model::SliderLook;
use ui_components::host::measure::use_rect;
use ui_components::motion::anim::Anim;
use ui_components::motion::presence::{
    Exit,
    spec::PresenceSpec,
    use_presence::{Presented, use_presence},
};
use ui_components::prelude::{Material, Surface};
use ui_components::root::chrome::RootChrome;
use ui_components::style::tokens::control_size::ControlSize;
use ui_core::geometry::units::Rect;
use ui_core::press::Press;
use ui_core::vocab::shown_word;

/// One button of the capsule.
fn button<T: Clone + PartialEq + 'static>(
    item: &ToolbarItem<T>,
    onpick: EventHandler<T>,
) -> Element {
    let value = item.value.clone();
    rsx! {
        Button {
            label: item.label.clone(),
            title: Some(item.label.clone()),
            title_shortcut: item.shortcut.clone(),
            bezel: Bezel::Toolbar,
            size: ControlSize::Large,
            image: ImagePosition::Only,
            icon: Some(IconSource::from(item.icon)),
            value: item.check,
            availability: item.availability,
            onclick: move |_: Press| onpick.call(value.clone()),
        }
    }
}

/// The capsule's progress bar, its handlers all one `ScrubEvent`.
fn scrub(slot: &ScrubSlot, onscrub: EventHandler<ScrubEvent>) -> Element {
    rsx! {
        span { class: "anyview-capsule-scrub",
            Scrubber {
                label: slot.label.clone(),
                position: slot.position,
                length: slot.length,
                buffered: slot.buffered.clone(),
                availability: slot.availability,
                onscrubstart: move |at| onscrub.call(ScrubEvent::Start(at)),
                onscrub: move |at| onscrub.call(ScrubEvent::Move(at)),
                onscrubend: move |at| onscrub.call(ScrubEvent::End(at)),
                onscrubcancel: move |()| onscrub.call(ScrubEvent::Cancel),
                onseek: move |at| onscrub.call(ScrubEvent::Seek(at)),
            }
        }
    }
}

/// The capsule's level: a level-look slider whose speaker is slashed at zero.
fn level(slot: &LevelSlot, onlevel: EventHandler<Fraction>) -> Element {
    let muting = slot.value == Fraction(0);
    rsx! {
        span { class: "anyview-capsule-level",
            Slider {
                label: slot.label.clone(),
                value: slot.value,
                look: SliderLook::Level,
                glyph: LevelGlyph::Volume(muting),
                availability: slot.availability,
                onchange: move |next| onlevel.call(next),
            }
        }
    }
}

/// `wide` for a capsule that holds a progress bar, which stretches it; no attribute otherwise.
fn span_of<T>(slots: &[&CapsuleSlot<T>]) -> Option<&'static str> {
    slots
        .iter()
        .any(|slot| matches!(slot, CapsuleSlot::Scrub(_)))
        .then_some("wide")
}

/// The slots of `slots` that `fit` leaves showing on a stage `stage` pixels wide, by reference,
/// in their own order. A dropped slot is not rendered at all (not `display:none`): it takes no
/// tab stop, no accessibility node and no handler, and the capsule's width follows what is drawn.
fn drawn<T>(slots: &[RankedSlot<T>], stage: Option<u32>) -> Vec<&CapsuleSlot<T>> {
    slots
        .iter()
        .zip(fit(slots, stage))
        .filter(|(_, state)| *state)
        .map(|(one, _)| &one.slot)
        .collect()
}

/// The whole pixels of a measure: the fraction is dropped, a negative or not-a-number one is 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a saturating cast, which is the meaning wanted"
)]
fn whole_pixels(width: f32) -> u32 {
    width as u32
}

/// The whole pixels of width the capsule's stage has, once measured.
fn stage_width(rect: Option<Rect>) -> Option<u32> {
    rect.map(|rect| whole_pixels(rect.size.width.0))
        .filter(|width| *width > 0)
}

/// Until the stage is measured the capsule cannot know what fits, so it is laid out but not seen
/// or touched (as a popover is before it is placed); it shows once fitted, never as a wide
/// capsule that then thins.
fn unmeasured_style(width: Option<u32>) -> Option<&'static str> {
    match width {
        Some(_) => None,
        None => Some("visibility:hidden;pointer-events:none"),
    }
}

/// A capsule of `slots`, each with the priority at which it drops when the stage is too narrow
/// (`CapsuleSlot::essential` / `droppable`; the progress bar never drops below its least width).
/// `label` names the toolbar to a screen reader. `onpick` hears a button's
/// value; `onpointerenter` and `onpointerleave` tell the owner when the pointer is over the
/// capsule, which is when it must not hide. `onscrub` hears the progress bar of a `Scrub` slot and
/// `onlevel` the level of a `Level` slot. `on_hidden` runs once after a hide has settled; a
/// show while it leaves takes the hide back.
#[component]
pub(crate) fn Capsule<T: Clone + PartialEq + 'static>(
    label: String,
    slots: Vec<RankedSlot<T>>,
    shown: bool,
    #[props(default)] on_hidden: EventHandler<()>,
    onpick: EventHandler<T>,
    #[props(default)] onpointerenter: EventHandler<()>,
    #[props(default)] onpointerleave: EventHandler<()>,
    #[props(default)] onscrub: EventHandler<ScrubEvent>,
    #[props(default)] onlevel: EventHandler<Fraction>,
) -> Element {
    let Presented { presence, alias } = use_presence(
        shown,
        PresenceSpec {
            enter: Anim::PaletteFade,
            exit: Exit::Fade,
        },
        Some(on_hidden),
    );
    let stage = use_rect();
    let width = stage_width(stage.rect());
    let drawn = drawn(&slots, width);
    rsx! {
        // The scope stays whatever is drawn: it measures the stage.
        div {
            class: "anyview-capsule-scope",
            onmounted: move |event| stage.on_mounted(event),
            Surface {
                material: Material::Osd,
                chrome: Some(RootChrome::Transparent),
                // A stage too narrow for even the slots that never drop leaves no pill, not an
                // empty one.
                if !drawn.is_empty() {
                    div {
                        class: "anyview-capsule",
                        role: "toolbar",
                        "aria-label": "{label}",
                        "data-shown": shown_word(presence.shown()),
                        "data-presence": presence.drawn_slug(),
                        "data-pulse": alias.slug(),
                        "data-span": span_of(&drawn),
                        style: unmeasured_style(width),
                        onpointerenter: move |_| onpointerenter.call(()),
                        onpointerleave: move |_| onpointerleave.call(()),
                        for slot in drawn.iter() {
                            match slot {
                                CapsuleSlot::Item(item) => rsx! { {button(item, onpick)} },
                                CapsuleSlot::Readout(text) => rsx! {
                                    span { class: "anyview-capsule-readout", "{text}" }
                                },
                                CapsuleSlot::Divider => rsx! {
                                    span { class: "anyview-capsule-divider", role: "separator" }
                                },
                                CapsuleSlot::Scrub(slot) => scrub(slot, onscrub),
                                CapsuleSlot::Level(slot) => level(slot, onlevel),
                            }
                        }
                    }
                }
            }
        }
    }
}

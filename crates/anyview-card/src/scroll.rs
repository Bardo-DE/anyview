//! The box a long page scrolls in: the wheel is the window's own scrolling, the keys are taken
//! here. A window leaves a scroll key to the document as soon as anything around the focus listens
//! for keys, as most programs do at their root, so the box cannot leave them to the window.

use dioxus::prelude::*;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use ui_blitz::{ElementId, ScrollAnimate, ScrollAxis, ScrollCmd, ScrollHandle, use_scroll_handle};
use ui_components::host::measure::client_rect;

/// What an arrow moves by.
const LINE: f64 = 40.0;
/// A page keeps this much of what was in sight, and moves at least this part of it.
const OVERLAP: f64 = 40.0;
const LEAST: f64 = 0.8;

static BOXES: AtomicU64 = AtomicU64::new(0);

/// How far a key goes.
#[derive(Debug, Clone, Copy)]
enum Move {
    Line(ScrollAxis, f64),
    /// One page down, or up when negative.
    Page(f64),
    Top,
    Bottom,
}

fn move_of(event: &KeyboardEvent) -> Option<Move> {
    let held = event.modifiers();
    if held.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META) {
        return None;
    }
    let back = held.contains(Modifiers::SHIFT);
    // Keys by their names, as the web writes them.
    Some(match event.key().to_string().as_str() {
        "ArrowUp" => Move::Line(ScrollAxis::Y, -1.0),
        "ArrowDown" => Move::Line(ScrollAxis::Y, 1.0),
        "ArrowLeft" => Move::Line(ScrollAxis::X, -1.0),
        "ArrowRight" => Move::Line(ScrollAxis::X, 1.0),
        "PageUp" => Move::Page(-1.0),
        "PageDown" => Move::Page(1.0),
        "Home" => Move::Top,
        "End" => Move::Bottom,
        " " => Move::Page(if back { -1.0 } else { 1.0 }),
        _ => return None,
    })
}

/// Sends `to` to the box `element` names, which is `mounted`.
fn go(scroll: ScrollHandle, element: ElementId, mounted: Option<Rc<MountedData>>, to: Move) {
    let animate = ScrollAnimate::Smooth;
    let edge = |offset| ScrollCmd::To {
        element: element.clone(),
        axis: ScrollAxis::Y,
        offset,
        animate,
    };
    match to {
        Move::Line(axis, way) => scroll.send(ScrollCmd::By {
            element,
            axis,
            delta: way * LINE,
            animate,
        }),
        Move::Top => scroll.send(edge(0.0)),
        // The window keeps an offset inside what there is to scroll.
        Move::Bottom => scroll.send(edge(f64::MAX)),
        Move::Page(way) => {
            let Some(mounted) = mounted else {
                return;
            };
            // The box's height is read from a task: the document is not to be read in a handler.
            spawn(async move {
                if let Some(rect) = client_rect(&mounted).await {
                    let seen = f64::from(rect.size.height.0);
                    scroll.send(ScrollCmd::By {
                        element,
                        axis: ScrollAxis::Y,
                        delta: way * (seen * LEAST).max(seen - OVERLAP),
                        animate,
                    });
                }
            });
        }
    }
}

/// `children` in a box that scrolls both ways and takes the keyboard when it is clicked or tabbed
/// to. The keys it scrolls by go no further; every other key does.
#[component]
pub(crate) fn Scrolls(label: String, children: Element) -> Element {
    let id = use_hook(|| format!("anyview-scroll-{}", BOXES.fetch_add(1, Ordering::Relaxed)));
    let scroll = use_scroll_handle();
    let mut mounted = use_signal(|| None::<Rc<MountedData>>);
    let element = ElementId::new(id.clone());
    rsx! {
        div {
            id: "{id}",
            class: "anyview-scroll",
            tabindex: "0",
            role: "group",
            "aria-label": "{label}",
            onmounted: move |event: MountedEvent| mounted.set(Some(event.data())),
            onkeydown: move |event: KeyboardEvent| {
                let (Some(to), Some(scroll)) = (move_of(&event), scroll.clone()) else {
                    return;
                };
                event.prevent_default();
                event.stop_propagation();
                go(scroll, element.clone(), mounted.peek().clone(), to);
            },
            {children}
        }
    }
}

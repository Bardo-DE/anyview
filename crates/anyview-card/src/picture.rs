//! A picture, drawn from the window's own graphics device: its pixels are written there once and
//! never packed into an address.

use anyview::Page;
use dioxus::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_blitz::{PixelFormat, Pixels, TextureFit, TextureLayer, use_gpu};
use ui_components::components::overlays::skeleton::{Skeleton, SkeletonShape};
use ui_components::root::common::Common;

/// The picture that `page` is, as large as its box allows. The device comes with the window's first
/// frame: until then, and where there is none, a block stands in its place.
#[component]
pub(crate) fn Picture(page: Arc<Page>, label: String) -> Element {
    let gpu = use_gpu();
    let texture = use_hook(|| gpu.handle());
    let written = use_hook(|| Rc::new(RefCell::new(None::<Arc<Page>>)));
    let is_written = written
        .borrow()
        .as_ref()
        .is_some_and(|written| Arc::ptr_eq(written, &page));
    let is_shown = is_written || {
        // Written while rendering: the texture is this component's own, and a change of it draws
        // the window again by itself.
        let done = gpu.device().is_some()
            && pixels(&page).is_some_and(|pixels| texture.update(&pixels).is_ok());
        if done {
            *written.borrow_mut() = Some(page.clone());
        }
        done
    };
    rsx! {
        div { class: "anyview-picture", "data-state": if is_shown { "ready" } else { "pending" },
            TextureLayer {
                texture: Some(texture),
                fit: TextureFit::Contain,
                common: Common {
                    aria_label: Some(label),
                    ..Common::default()
                },
            }
            if !is_shown {
                div { class: "anyview-picture-pending",
                    Skeleton { shape: SkeletonShape::Block }
                }
            }
        }
    }
}

fn pixels(page: &Page) -> Option<Pixels<'_>> {
    let Page::Image(image) = page else {
        return None;
    };
    let size = image.size();
    // Pixels that do not fill their size are not drawn.
    Pixels::new(
        PixelFormat::Rgba8Straight,
        size.width,
        size.height,
        image.as_rgba(),
    )
    .ok()
}

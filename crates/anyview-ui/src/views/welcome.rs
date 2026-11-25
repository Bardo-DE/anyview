//! The window of a launch with no file: what a mature viewer shows instead of nothing. A line of
//! welcome, an Open button that asks the desktop's file dialog, and the window itself is a drop
//! target. What is chosen or dropped goes to the host as the files to open, which opens each in a
//! window of its own and closes this one.

use super::app::{StylesWatch, use_look};
use super::press::press_of;
use crate::io::{DesktopService, Done, HostRequest};
use crate::{Act, Chords, Edge, Look, Press, stylesheet};
use anyview_core::FilePath;
use dioxus::prelude::*;
use futures_util::StreamExt;
use keymap::Context;
use ui_components::components::chrome::titlebar_parts::TitleParts;
use ui_components::components::chrome::window_frame::WindowTitlebar;
use ui_components::components::controls::button_model::Answers;
use ui_components::file_drop::hook::use_file_drop;
use ui_components::focus::soon::focus_soon;
use ui_components::prelude::*;

/// The root of the welcome window: a toolkit `Ds` root, the stylesheet and the welcome. It reads its
/// `Edge` from the context the binary provides, as the viewer's does.
#[component]
pub fn WelcomeApp() -> Element {
    let look = use_look(Look::default());
    let styles = use_memo(move || look().styles);
    let now = look();
    rsx! {
        Ds {
            appearance: now.appearance,
            system: now.system,
            styles: ReadSignal::from(styles),
            custom_styles: now.custom_styles,
            material: Material::Window,
            AppStyle { css: stylesheet() }
            if let Some(rescue) = now.rescue.clone() {
                StylesWatch { rescue }
            }
            Welcome {}
        }
    }
}

/// The line under the welcome title: choosing is offered only with a file chooser to ask.
fn welcome_words(can_pick: bool) -> &'static str {
    if can_pick {
        "Choose a picture, a document or a recording, or drop one on this window."
    } else {
        "Drop a picture, a document or a recording on this window."
    }
}

#[component]
fn Welcome() -> Element {
    let edge = use_hook(consume_context::<Edge>);
    let toasts = use_toasts();
    // The file dialog's answer, and the host's notices, come back through the mailbox.
    let mailbox = edge.clone();
    use_future(move || {
        let taken = mailbox.take_mailbox();
        let edge = mailbox.clone();
        async move {
            let Some(mut inbox) = taken else { return };
            while let Some(done) = inbox.next().await {
                if let Done::Chosen { files } = done {
                    edge.request(HostRequest::OpenFiles(files));
                } else if let Done::Notice(notice) = done {
                    toasts.push(notice.text, None);
                }
            }
        }
    });
    let dropped = edge.clone();
    let drop = use_file_drop(move |files: ui_components::file_drop::drag::FileDrop| {
        let paths: Vec<FilePath> = files
            .paths
            .iter()
            .filter_map(|path| FilePath::new(path).ok())
            .collect();
        if !paths.is_empty() {
            dropped.request(HostRequest::OpenFiles(paths));
        }
    });
    // Without a file chooser Open… and ⌘O are not there; dropping a file still opens it.
    let can_pick = edge.platform().has(DesktopService::FileChooser);
    let (pick, key) = (edge.clone(), edge);
    let keymap = use_keys();
    rsx! {
        div {
            class: "viewer-welcome",
            tabindex: "0",
            "data-drop": drop.drop_attr(),
            // A Mac's empty viewer window has no context menu: a secondary click does nothing.
            oncontextmenu: move |event: MouseEvent| event.prevent_default(),
            onmounted: move |event| {
                focus_soon(event.data());
                drop.mounted(event);
            },
            onkeydown: move |event: KeyboardEvent| {
                // Open asks for the dialog, Close closes the window.
                match press_of(keymap, &event, Context::Normal, Chords::Viewer) {
                    Some(Press::Act(Act::OpenFile)) if can_pick => {
                        event.prevent_default();
                        key.request(HostRequest::PickFile);
                    }
                    Some(Press::Act(Act::Close)) => {
                        event.prevent_default();
                        key.request(HostRequest::CloseWindow);
                    }
                    Some(_) | None => {}
                }
            },
            WindowTitlebar {
                title: anyview_core::APP_NAME.to_owned(),
                parts: TitleParts::default(),
                lights: true,
            }
            div { class: "viewer-welcome-body",
                EmptyState {
                    title: "Open a file to view it",
                    description: Some(welcome_words(can_pick).into()),
                    icon: Some(Icon::Image),
                    action: can_pick.then(|| rsx! {
                        Button {
                            label: "Open\u{2026}",
                            answers: Answers::Return,
                            onclick: move |_| pick.request(HostRequest::PickFile),
                        }
                    }),
                }
            }
        }
    }
}

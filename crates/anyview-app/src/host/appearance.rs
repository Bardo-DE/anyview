//! The appearance the windows follow, live: the system's preferences
//! and the person's `style.css` for this program, one watch of each for every window the program
//! opens. Both are read here and never written.

use super::watch::{Watcher, WindowWatch};
use anyview_core::FilePath;
use anyview_ui::{Look, LookFeed, LookSender, StylesRescue};
use futures_util::StreamExt as _;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use tokio::runtime::Handle;
use ui_components::prelude::Appearance;

mod styling;
mod system;

use styling::Sheet;
pub use styling::Styling;
pub use system::System;
use system::{Preferred, preferred};

/// The look every window follows, and the means to hand it to a window.
#[derive(Debug, Clone)]
pub struct Appearances {
    feed: LookFeed,
    /// The watch of `style.css`, which lasts as long as the appearances do.
    _sheet: Option<Arc<WindowWatch>>,
}

impl Appearances {
    /// Read the system's preferences from `system` and the `style.css` of `styling`, and keep
    /// both live: the preferences are followed on `runtime`, the file through `watcher`, and
    /// every change reaches the windows. Without a watcher the file is read this once. On macOS
    /// this is to be polled on the main thread.
    pub async fn follow(
        styling: Styling,
        system: System,
        runtime: &Handle,
        watcher: Option<&Watcher>,
    ) -> Appearances {
        let (current, changes) = system.open().await;
        let sheet = Sheet::read(styling);
        let file = sheet.file();
        let (sender, feed) = LookFeed::new(Look::default());
        let shared = Arc::new_cyclic(|me: &Weak<Shared>| {
            let me = me.clone();
            Shared {
                state: Mutex::new(State {
                    preferred: current,
                    sheet,
                }),
                sender,
                turn_on: Arc::new(move || {
                    if let Some(shared) = me.upgrade() {
                        shared.change(|state| state.sheet.turn_on_again());
                    }
                }),
            }
        });
        // The first look carries the sheet, and the guard begins its record.
        shared.change(|_| {});
        let watch = watcher
            .zip(file)
            .and_then(|(watcher, file)| watch_sheet(watcher, file, &shared));
        if let Some(mut changes) = changes {
            runtime.spawn(async move {
                while let Some(said) = changes.next().await {
                    shared.change(|state| state.preferred = preferred(said));
                }
            });
        }
        Appearances {
            feed,
            _sheet: watch,
        }
    }

    /// A look that never changes: for a window with no system to follow.
    #[must_use]
    pub fn fixed(look: Look) -> Appearances {
        let (_sender, feed) = LookFeed::new(look);
        Appearances { feed, _sheet: None }
    }

    /// The look now.
    #[must_use]
    pub fn current(&self) -> Look {
        self.feed.current()
    }

    /// The feed a window follows.
    #[must_use]
    pub fn feed(&self) -> LookFeed {
        self.feed.clone()
    }
}

/// Read `file` into the look again whenever it changes. The folder is made so that there is one
/// to watch before the person writes the file.
fn watch_sheet(
    watcher: &Watcher,
    file: FilePath,
    shared: &Arc<Shared>,
) -> Option<Arc<WindowWatch>> {
    if let Some(folder) = file.parent()
        && let Err(error) = std::fs::create_dir_all(folder.as_path())
    {
        log::warn!("style.css will not be followed: {error}");
        return None;
    }
    let shared = Arc::clone(shared);
    let watch = watcher.window(move |_| shared.change(|state| state.sheet.reread()));
    match watch.watch(&file) {
        Ok(()) => Some(Arc::new(watch)),
        Err(error) => {
            log::warn!("style.css will not be followed: {error}");
            None
        }
    }
}

/// The state the watches change, and where the resulting look goes.
struct Shared {
    state: Mutex<State>,
    sender: LookSender,
    /// The button Turn On Again of every window's rescue: one closure, so equal looks stay equal.
    turn_on: Arc<dyn Fn() + Send + Sync>,
}

struct State {
    preferred: Preferred,
    sheet: Sheet,
}

impl Shared {
    /// Change the state and tell the windows when the look it makes is a new one.
    fn change(&self, change: impl FnOnce(&mut State)) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut state);
        let look = state.look(&self.turn_on);
        self.sender.set(look);
    }
}

impl State {
    /// What a window draws: the system's preferences with the sheet, drawn or not as the crash
    /// guard says.
    fn look(&mut self, turn_on: &Arc<dyn Fn() + Send + Sync>) -> Look {
        let drawn = self.sheet.draw();
        Look {
            appearance: Appearance {
                accent: self.preferred.accent,
                ..Appearance::default()
            },
            system: self.preferred.system,
            styles: drawn.styles,
            custom_styles: drawn.custom,
            rescue: drawn
                .guard
                .map(|guard| StylesRescue::new(guard, Arc::clone(turn_on))),
        }
    }
}

#[cfg(test)]
mod tests;

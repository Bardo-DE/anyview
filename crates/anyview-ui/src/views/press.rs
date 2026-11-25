//! A key event as the viewer reads it. The keymap says what a chord means (`ui_components::keys`): the one
//! that resolves to an action of the viewer's is that action, and a key with no command modifier is
//! the key itself. Which modifier is Command or Ctrl is never decided here.

use crate::{Act, Chords, Press};
use anyview_machines::seam::{app, rows, standing};
use dioxus::html::ModifiersInteraction as _;
use dioxus::prelude::{Key, KeyboardEvent, Modifiers, NamedKey, use_hook};
use keymap::{Context, DefaultChord, Platform};
use ui_components::prelude::{Keys, use_keys};
use ui_core::command::chord_of;
use ui_core::vocab::{Shortcut, ShortcutKey};

/// The platform's command key, whichever one the platform reports it as: Control or Meta
/// (Command on our desktop and the Mac).
pub(crate) const COMMAND_KEYS: Modifiers = Modifiers::CONTROL.union(Modifiers::META);

/// The keys that make a press a chord rather than typing: the command key and Option.
pub(crate) const CHORD_KEYS: Modifiers = COMMAND_KEYS.union(Modifiers::ALT);

/// The window's keymap, with the viewer's own actions declared on it once. An app's registration
/// replaces its earlier one, so the rows are added one at a time to a growing registration and a
/// row the keymap refuses (a chord the person's system keeps for itself) is left out, leaving that
/// one action unbound and no other. A hosted viewer (`Chords::None`) declares nothing: the host's
/// keymap is its own, and the viewer's actions are not in it.
pub(super) fn use_viewer_keys(chords: Chords) -> Keys {
    let keys = use_keys();
    use_hook(|| {
        if chords == Chords::None {
            return;
        }
        if let Some(app) = app() {
            let mut held = standing(&app);
            let _forgone = keys.register(&app, &held);
            for (action, chord) in rows() {
                let next = held.clone().action(action, chord);
                if keys.register(&app, &next).is_ok() {
                    held = next;
                }
            }
        }
    });
    keys
}

/// What `event` is to the viewer, or `None` for a modifier alone, a chord nothing here answers and
/// a key it has no use for. `context` is `Context::TextEntry` where a text field has the focus.
/// With `Chords::None` the keymap is not asked: a chord is the host's, whatever it is bound to.
pub(super) fn press_of(
    keys: Keys,
    event: &KeyboardEvent,
    context: Context,
    chords: Chords,
) -> Option<Press> {
    if chords == Chords::Viewer
        && let Some(act) = keys.action_of(event, context).as_ref().and_then(Act::of)
    {
        return Some(Press::Act(act));
    }
    plain_key(keys.platform(), &event.key(), event.modifiers()).map(Press::Key)
}

/// The key pressed with at most Shift held: a chord with Ctrl, Alt or Command is the keymap's or
/// nobody's. The menu key, and Shift+F10 on a keyboard without one, are the context menu.
fn plain_key(platform: Platform, key: &Key, held: Modifiers) -> Option<Shortcut> {
    if *key == Key::Named(NamedKey::ContextMenu)
        || (*key == Key::Named(NamedKey::F10) && held == Modifiers::SHIFT)
    {
        return Some(Shortcut(vec![ShortcutKey::ContextMenu]));
    }
    let chord = chord_of(platform, key, held)?;
    if chord
        .modifiers()
        .intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META)
    {
        return None;
    }
    Shortcut::from_default_chord(DefaultChord::new(false, chord))
}

#[cfg(test)]
mod tests {
    use super::*;
    use keymap::Desktop;

    fn ours() -> Platform {
        Platform::Linux {
            desktop: Desktop::Ours,
        }
    }

    #[test]
    fn a_key_is_plain_unless_a_command_modifier_is_held() {
        let letter = |text: &str| Key::Character(text.to_owned());
        // name, platform, key, modifiers, the keys read
        let cases = [
            (
                "a letter is lower case",
                ours(),
                letter("K"),
                Modifiers::empty(),
                Some(vec![ShortcutKey::Char('k')]),
            ),
            (
                "space is named",
                ours(),
                letter(" "),
                Modifiers::empty(),
                Some(vec![ShortcutKey::Space]),
            ),
            (
                "shift is kept",
                ours(),
                Key::Named(NamedKey::ArrowLeft),
                Modifiers::SHIFT,
                Some(vec![ShortcutKey::Shift, ShortcutKey::Left]),
            ),
            (
                "shift and equals is plus",
                ours(),
                letter("="),
                Modifiers::SHIFT,
                Some(vec![ShortcutKey::Char('+')]),
            ),
            (
                "the menu key",
                ours(),
                Key::Named(NamedKey::ContextMenu),
                Modifiers::empty(),
                Some(vec![ShortcutKey::ContextMenu]),
            ),
            (
                "shift f10 is the menu key",
                ours(),
                Key::Named(NamedKey::F10),
                Modifiers::SHIFT,
                Some(vec![ShortcutKey::ContextMenu]),
            ),
            (
                "command is the keymap's",
                ours(),
                letter("k"),
                Modifiers::META,
                None,
            ),
            (
                "so is control",
                Platform::Windows,
                letter("k"),
                Modifiers::CONTROL,
                None,
            ),
            (
                "a modifier alone is no key",
                ours(),
                Key::Named(NamedKey::Shift),
                Modifiers::SHIFT,
                None,
            ),
        ];
        for (name, platform, key, held, want) in cases {
            let got = plain_key(platform, &key, held).map(|shortcut| shortcut.keys());
            assert_eq!(got, want, "{name}");
        }
    }
}

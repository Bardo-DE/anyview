//! A new look from the desktop re-themes a window that is already open: the feed the program
//! hands every window changes, and the window's own colours follow, with no reopening.

use crate::support;

use anyview_ui::{Look, LookFeed};
use std::time::Duration;
use support::{VIEW, Wiring, folder, wired};
use ui_components::prelude::{Appearance, Theme};
use ui_components::style::kit::{Styles, UserStyle};
use ui_harness::Harness;

fn look(theme: Theme) -> Look {
    Look::from(Appearance {
        theme,
        ..Appearance::default()
    })
}

/// How light the window's corner is, 0 to 255: the ground the file sits on.
fn ground(harness: &mut Harness) -> u32 {
    let image = harness.render().unwrap();
    let pixel = image.get_pixel(VIEW.width - 4, VIEW.height - 4);
    (u32::from(pixel.0[0]) + u32::from(pixel.0[1]) + u32::from(pixel.0[2])) / 3
}

#[test]
fn a_new_look_re_themes_the_open_window_and_a_window_without_a_feed_keeps_its_own() {
    let (_dir, paths) = folder(&[("anyview-text", "notes.txt", "a.txt")]);
    let (tx, feed) = LookFeed::new(look(Theme::Light));
    let wiring = Wiring {
        feed: Some(feed),
        ..Wiring::default()
    };
    let (mut harness, _, _) = wired(&paths, 0, Appearance::default(), wiring);
    harness.advance(Duration::from_millis(500));
    let light = ground(&mut harness);

    tx.set(look(Theme::Dark));
    harness.advance(Duration::from_millis(800));
    let dark = ground(&mut harness);
    assert!(light > dark + 60, "light {light}, then dark {dark}");

    tx.set(look(Theme::Light));
    harness.advance(Duration::from_millis(800));
    assert!(ground(&mut harness) > dark + 60, "back to light");

    let pinned = Appearance {
        theme: Theme::Dark,
        ..Appearance::default()
    };
    let (mut own, _, _) = wired(&paths, 0, pinned, Wiring::default());
    own.advance(Duration::from_millis(500));
    assert!(
        light > ground(&mut own) + 60,
        "no feed: the launch look stays"
    );
}

/// A look that carries `css` as the person's sheet for this program.
fn styled(css: &str, custom_styles: bool) -> Look {
    Look {
        styles: Styles {
            app: UserStyle(css.to_owned()),
            ..Styles::default()
        },
        custom_styles,
        ..Look::default()
    }
}

#[test]
fn the_apps_style_sheet_is_in_the_document_until_the_person_turns_styles_off() {
    let (_dir, paths) = folder(&[("anyview-text", "notes.txt", "a.txt")]);
    let (tx, feed) = LookFeed::new(styled(".viewer { --probe: 1; }", true));
    let wiring = Wiring {
        feed: Some(feed),
        ..Wiring::default()
    };
    let (mut harness, _, _) = wired(&paths, 0, Appearance::default(), wiring);
    harness.advance(Duration::from_millis(500));
    let sheet = "style[data-ds-style=app]";
    assert_eq!(harness.count(sheet), 1, "the app's sheet has its element");
    assert!(harness.html().contains("--probe"), "with the rule in it");

    tx.set(styled(".viewer { --probe: 1; }", false));
    harness.advance(Duration::from_millis(500));
    assert_eq!(harness.count(sheet), 0, "turned off, none is drawn");
}

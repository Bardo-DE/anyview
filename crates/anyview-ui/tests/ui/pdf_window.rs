//! A PDF in the viewer window under the harness: it opens, its tiles arrive as the workers answer
//! and show as texture layers, ⌘F finds text and the next hit moves the page, a link goes where it
//! points, and the zoom follows a pinch and the wheel under Command. Workers run each job where it
//! is submitted, so an answer is in the mailbox by the time the harness looks.

use crate::pdf_fixture;
use crate::support;

use anyview_core::{PageIndex, Permille, Resume, Zoom};
use anyview_ui::{HostRequest, NaturalSize, SizeBasis};
use dioxus::prelude::Modifiers;
use std::path::PathBuf;
use std::time::Duration;
use support::{Memory, Requests, VIEW, Wiring, shot, window, wired};
use ui_components::host::gesture::{Gesture, GesturePhase, Magnification, ScrollSource};
use ui_components::prelude::{Appearance, Point, Px, ShortcutKey};
use ui_harness::{Harness, Input};

/// The fixture written to a scratch folder: three pages, a find target on two of them, links.
fn fixture() -> (tempfile::TempDir, Vec<PathBuf>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.pdf");
    std::fs::write(&path, pdf_fixture::fixture_bytes()).unwrap();
    (dir, vec![std::fs::canonicalize(path).unwrap()])
}

fn opened() -> (tempfile::TempDir, Harness, Requests) {
    let (dir, paths) = fixture();
    let (mut harness, requests) = window(&paths, 0, Appearance::default());
    harness.advance(Duration::from_millis(500));
    (dir, harness, requests)
}

fn middle() -> Point {
    Point {
        x: Px(VIEW.width as f32 / 2.0),
        y: Px(VIEW.height as f32 / 2.0),
    }
}

/// What the capsule reads out: the page and the zoom.
fn capsule(harness: &Harness) -> String {
    harness.text_of(".anyview-capsule").unwrap_or_default()
}

fn saved(harness: &mut Harness, name: &str) {
    if let Some(path) = shot(name) {
        harness.render().unwrap().save(path).unwrap();
    }
}

fn settle(harness: &mut Harness) {
    harness.advance(Duration::from_millis(300));
}

fn type_text(harness: &mut Harness, text: &str) {
    for c in text.chars() {
        harness.send(Input::key(ShortcutKey::Char(c)));
    }
    settle(harness);
}

#[test]
fn a_pdf_opens_with_its_pages_laid_out_and_its_tiles_drawn() {
    let (_dir, mut harness, _) = opened();
    assert!(
        harness.count(".viewer-pdf-page") >= 1,
        "the first page is in the room"
    );
    assert!(
        harness.count(".viewer-pdf-tile") >= 1,
        "its tiles arrived from the workers and are layers"
    );
    assert!(
        capsule(&harness).contains("1 of 3"),
        "{}",
        capsule(&harness)
    );
    saved(&mut harness, "pdf-opened.png");
}

#[test]
fn command_f_finds_text_in_the_palette_and_the_next_hit_moves_the_page() {
    let (_dir, mut harness, _) = opened();
    assert_eq!(harness.count(".ds-palette"), 0, "no palette until asked");
    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char('f')));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-palette"), 1, "the palette is up");
    type_text(&mut harness, "fox");
    // "fox" is once on page 1 and twice on page 2: three hits, the one nearest the reader first.
    let listed = harness.text_of(".ds-palette").unwrap_or_default();
    assert!(
        listed.contains("In This File") && listed.contains("Page 1") && listed.contains("Page 2"),
        "the hits are listed by their pages: {listed}"
    );
    assert!(
        harness.count(".viewer-pdf-hit") >= 1,
        "the hit is marked over the page behind the palette"
    );
    saved(&mut harness, "pdf-find.png");
    harness.send(Input::key(ShortcutKey::Enter));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-palette"), 0, "Enter jumps and closes");
    assert!(
        capsule(&harness).contains("1 of 3"),
        "the capsule reads the hit: {}",
        capsule(&harness)
    );

    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char('g')));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("2 of 3"),
        "the next hit is on page 2: {}",
        capsule(&harness)
    );
    saved(&mut harness, "pdf-find-next.png");

    harness.send(Input::chord(
        &[ShortcutKey::Super, ShortcutKey::Shift],
        ShortcutKey::Char('g'),
    ));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("1 of 3"),
        "and the previous is back on page 1: {}",
        capsule(&harness)
    );

    harness.send(Input::key(ShortcutKey::Escape));
    settle(&mut harness);
    assert_eq!(
        harness.count(".viewer-pdf-hit"),
        0,
        "Esc takes the marks away"
    );
}

#[test]
fn keys_typed_in_the_find_palette_are_text_and_not_commands_of_the_stage() {
    let (_dir, mut harness, _) = opened();
    let before = capsule(&harness);
    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char('f')));
    settle(&mut harness);
    // `9` fits the width and `+` zooms in when a stage hears them.
    type_text(&mut harness, "9+");
    assert!(
        harness
            .text_of(".ds-palette")
            .unwrap_or_default()
            .contains("No matches"),
        "the keys were typed into the query"
    );
    assert_eq!(capsule(&harness), before, "and moved nothing");
}

#[test]
fn a_link_to_a_page_goes_there_and_a_web_link_goes_to_the_host() {
    let (_dir, mut harness, requests) = opened();
    assert!(
        harness.count(".viewer-pdf-link") >= 2,
        "the page's links are over it"
    );
    let links = harness.centre(".viewer-pdf-link").unwrap();
    harness.send(Input::click(links));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("3 of 3"),
        "the first link leads to page 3: {}",
        capsule(&harness)
    );
    harness.send(Input::key(ShortcutKey::PageUp));
    harness.send(Input::key(ShortcutKey::PageUp));
    settle(&mut harness);
    let web = harness.centre(".viewer-pdf-link:nth-last-child(1)");
    assert!(
        web.is_some(),
        "back on page 1 the web link is the last of its links"
    );
    harness.send(Input::click(web.unwrap()));
    settle(&mut harness);
    assert!(
        requests
            .lock()
            .unwrap()
            .contains(&HostRequest::OpenUri("https://example.com/".to_owned())),
        "{:?}",
        requests.lock().unwrap()
    );
}

#[test]
fn a_pinch_and_the_wheel_under_control_zoom_and_the_wheel_alone_scrolls() {
    let (_dir, mut harness, _) = opened();
    let zoom_of = |harness: &Harness| {
        capsule(harness)
            .split('%')
            .next()
            .and_then(|head| head.rsplit(char::is_whitespace).next().map(str::to_owned))
            .unwrap_or_default()
    };
    let at = middle();
    let before = capsule(&harness);
    harness.send(Input::gesture(Gesture::Pinch {
        phase: GesturePhase::Changed,
        by: Magnification(300),
        at,
    }));
    settle(&mut harness);
    let pinched = capsule(&harness);
    assert_ne!(before, pinched, "a pinch changes the zoom");
    harness.send(Input::gesture(Gesture::Scroll {
        source: ScrollSource::Wheel,
        phase: GesturePhase::Changed,
        by: Point {
            x: Px(0.0),
            y: Px(40.0),
        },
        at,
        held: Modifiers::META,
    }));
    settle(&mut harness);
    assert_ne!(pinched, capsule(&harness), "the wheel under Command zooms");
    let _ = zoom_of;
    saved(&mut harness, "pdf-zoomed.png");

    harness.send(Input::key(ShortcutKey::Char('9')));
    settle(&mut harness);
    let fitted = capsule(&harness);
    harness.send(Input::wheel(at, Px(0.0), Px(-700.0)));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("2 of 3"),
        "the wheel scrolls to the next page: {fitted} then {}",
        capsule(&harness)
    );
}

#[test]
fn the_panel_lists_the_pages_and_the_outline_and_each_goes_to_its_page() {
    let (_dir, mut harness, _) = opened();
    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char('i')));
    settle(&mut harness);
    support::pick_view(&mut harness, "Thumbnails");
    assert_eq!(
        harness.count(".viewer-thumb"),
        3,
        "a thumbnail for each page near the viewport"
    );
    saved(&mut harness, "pdf-panel.png");
    harness.send(Input::click(
        harness
            .centre(".viewer-thumbs .ds-list-item[aria-posinset='2']")
            .unwrap(),
    ));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("2 of 3"),
        "{}",
        capsule(&harness)
    );
    // The third row lies below the list's viewport until it is scrolled.
    let list = harness.centre(".viewer-thumbs").unwrap();
    harness.send(Input::wheel(list, Px(0.0), Px(-400.0)));
    settle(&mut harness);
    harness.send(Input::click(
        harness
            .centre(".viewer-thumbs .ds-list-item[aria-posinset='3']")
            .unwrap(),
    ));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("3 of 3"),
        "{}",
        capsule(&harness)
    );

    // The outline is the second view: four bookmarks, each to its page.
    support::pick_view(&mut harness, "Contents");
    assert_eq!(
        harness.count(".viewer-outline .ds-list-item"),
        4,
        "the fixture's bookmarks"
    );
    saved(&mut harness, "pdf-outline.png");
    harness.send(Input::click(
        harness
            .centre(".viewer-outline .ds-list-item[aria-posinset='4']")
            .unwrap(),
    ));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("3 of 3"),
        "Appendix: {}",
        capsule(&harness)
    );
}

#[test]
fn the_outline_folds_with_its_triangle_and_with_the_left_and_right_keys() {
    let (_dir, mut harness, _) = opened();
    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char('i')));
    settle(&mut harness);
    support::pick_view(&mut harness, "Contents");
    let rows = |harness: &Harness| harness.count(".viewer-outline .ds-list-item");
    assert_eq!(rows(&harness), 4, "Chapter One opens with its section");
    // The triangle of Chapter One folds its section away.
    harness.send(Input::click(
        harness
            .centre(".viewer-outline .ds-list-item[aria-posinset='1'] .ds-row-disclosure")
            .unwrap(),
    ));
    settle(&mut harness);
    assert_eq!(rows(&harness), 3, "the section is folded away");
    assert!(
        capsule(&harness).contains("1 of 3"),
        "folding goes to no page: {}",
        capsule(&harness)
    );
    // Click Chapter One's row to put the cursor on it; Right unfolds it and Left folds it again.
    harness.send(Input::click(
        harness
            .centre(".viewer-outline .ds-list-item[aria-posinset='1']")
            .unwrap(),
    ));
    settle(&mut harness);
    harness.send(Input::key(ShortcutKey::Right));
    settle(&mut harness);
    assert_eq!(rows(&harness), 4, "Right unfolds");
    harness.send(Input::key(ShortcutKey::Left));
    settle(&mut harness);
    assert_eq!(rows(&harness), 3, "Left folds the open branch");
}

#[test]
fn dragging_the_page_scrolls_it_with_the_pointer() {
    let (_dir, mut harness, _) = opened();
    // The first page is 568 pixels tall at the fit and the gap 12, so a drag of 590 up takes the
    // second page to the top of the room.
    let from = Point {
        x: Px(450.0),
        y: Px(595.0),
    };
    let to = Point {
        x: from.x,
        y: Px(5.0),
    };
    assert!(capsule(&harness).contains("1 of 3"));
    harness.send(Input::drag(from, to, 8));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("2 of 3"),
        "dragging up moves the next page into view: {}",
        capsule(&harness)
    );
}

#[test]
fn the_markup_of_a_pdf_with_the_find_palette_open_lints_clean() {
    let (_dir, mut harness, _) = opened();
    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char('f')));
    settle(&mut harness);
    let css = format!(
        "{}\n{}",
        ui_components::stylesheet(),
        anyview_ui::stylesheet()
    );
    let config = ui_lint::LintConfig::new(&ui_components::kits());
    // the toolkit's `TextureLayer` styles itself inline and its class has no rule (FINDINGS, open item
    // for the toolkit), so the lint flags the toolkit's own component and that one selector is let through.
    let offences: Vec<_> = ui_lint::markup(&harness.html(), &css, &config)
        .into_iter()
        .filter(|offence| offence.selector != "object.ds-texture-layer")
        .collect();
    assert!(offences.is_empty(), "{offences:#?}");
}

#[test]
fn a_pdf_opens_on_the_page_the_store_remembers() {
    let (_dir, paths) = fixture();
    let memory = Memory::with(
        &paths[0],
        Resume::Pdf {
            page: PageIndex(2),
            offset: Permille(0),
            zoom: Zoom::Fit,
        },
    );
    let wiring = Wiring {
        memory: Some(memory),
        ..Wiring::default()
    };
    let (mut harness, _, _) = wired(&paths, 0, Appearance::default(), wiring);
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("3 of 3"),
        "it opened where it was left: {}",
        capsule(&harness)
    );
}

#[test]
fn end_and_home_go_to_the_last_page_and_the_first_and_a_line_key_scrolls_in_the_page() {
    let (_dir, mut harness, _) = opened();
    harness.send(Input::key(ShortcutKey::End));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("3 of 3"),
        "End is the last page: {}",
        capsule(&harness)
    );
    harness.send(Input::key(ShortcutKey::Home));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("1 of 3"),
        "Home is the first: {}",
        capsule(&harness)
    );
    let before = harness.centre(".viewer-pdf-page");
    harness.send(Input::key(ShortcutKey::Down));
    settle(&mut harness);
    assert_ne!(
        harness.centre(".viewer-pdf-page"),
        before,
        "a line down moved the page up"
    );
}

#[test]
fn a_pdf_capsule_fits_a_window_at_its_least_width() {
    let (_dir, paths) = fixture();
    let (mut harness, _, _) = wired(
        &paths,
        0,
        Appearance::default(),
        Wiring {
            viewport: Some(ui_harness::Viewport {
                width: 480,
                height: 320,
                scale_percent: 100,
            }),
            ..Wiring::default()
        },
    );
    harness.advance(Duration::from_millis(500));
    harness.send(Input::pointer_move(Point {
        x: Px(240.0),
        y: Px(160.0),
    }));
    settle(&mut harness);
    let capsule = harness.rect(".anyview-capsule").expect("the capsule shows");
    assert!(
        capsule.origin.x.0 >= 0.0 && capsule.origin.x.0 + capsule.size.width.0 <= 480.0,
        "the capsule is inside the window: {capsule:?}"
    );
    assert_eq!(
        harness.count(".anyview-capsule .ds-button"),
        7,
        "all seven buttons at 480"
    );
}

#[test]
fn a_pdf_that_opens_with_the_panel_shown_asks_for_a_window_the_panel_widens() {
    let (_dir, paths) = fixture();
    let wiring = Wiring {
        panel: support::PanelStart::AsOpened,
        ..Wiring::default()
    };
    let (mut harness, requests, _) = wired(&paths, 0, Appearance::default(), wiring);
    harness.advance(Duration::from_millis(500));
    let sizes: Vec<SizeBasis> = requests
        .lock()
        .unwrap()
        .iter()
        .filter_map(|request| {
            if let HostRequest::SizeWindow(size) = request {
                Some(*size)
            } else {
                None
            }
        })
        .collect();
    let [SizeBasis::Natural(NaturalSize::Points(size))] = sizes[..] else {
        panic!("one size from the loaded page, in points: {sizes:?}");
    };
    // The first page is 612 by 792; the sidebar (232) opens beside it, so the page keeps its width.
    assert_eq!(
        (size.width.0, size.height.0),
        (612 + 232, 792),
        "the window is the page and the sidebar"
    );
}

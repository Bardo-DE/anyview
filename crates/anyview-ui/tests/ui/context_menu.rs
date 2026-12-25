//! The right-click menu under the harness: a secondary click opens it at the pointer, its rows are
//! what the palette offers for the open file, a pick runs, Esc closes, and the chrome is held
//! while it is up.

use crate::pdf_fixture;
use crate::support;

use anyview_core::{Edit, FileAction, QuarterTurn};
use anyview_ui::{Command, EditRequest, HostRequest, StageCommand};
use std::path::PathBuf;
use support::{
    Answer, FakeLine, FakePlayer, Requests, VIEW, Wiring, folder, settle, text_file, window, wired,
};
use ui_components::prelude::{Appearance, Point, Px, ShortcutKey};
use ui_core::press::PointerButton;
use ui_harness::{Harness, Input, Viewport};

const RULE: &str = "---";

fn at(x: f32, y: f32) -> Point {
    Point { x: Px(x), y: Px(y) }
}

fn right_click(harness: &mut Harness, to: Point) {
    harness.send(Input::press(to, PointerButton::Secondary));
    settle(harness);
}

/// The menu's lines in order, a rule as `---`.
fn menu(harness: &Harness) -> Vec<String> {
    const LABEL: &str = "class=\"ds-menu-label\">";
    const RULE_MARK: &str = "class=\"ds-menu-separator\"";
    let html = harness.html();
    let mut found: Vec<(usize, String)> = html
        .match_indices(LABEL)
        .map(|(at, _)| {
            let from = at + LABEL.len();
            let to = html[from..].find('<').map_or(html.len(), |end| from + end);
            (at, html[from..to].to_owned())
        })
        .collect();
    found.extend(
        html.match_indices(RULE_MARK)
            .map(|(at, _)| (at, RULE.to_owned())),
    );
    found.sort();
    found.into_iter().map(|(_, line)| line).collect()
}

/// The palette's text for the open file.
fn palette(harness: &mut Harness) -> String {
    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char('k')));
    settle(harness);
    let text = harness.text_of(".ds-palette").unwrap_or_default();
    harness.send(Input::key(ShortcutKey::Escape));
    settle(harness);
    text
}

fn picture() -> (tempfile::TempDir, Harness, Requests) {
    let (dir, paths) = folder(&[("anyview-image", "quadrants.png", "quadrants.png")]);
    let (mut harness, requests) = window(&paths, 0, Appearance::default());
    settle(&mut harness);
    (dir, harness, requests)
}

fn asked(requests: &Requests) -> Vec<HostRequest> {
    requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| {
            !matches!(
                request,
                HostRequest::Opened(_)
                    | HostRequest::Watch(_)
                    | HostRequest::Remember(_)
                    | HostRequest::Unwatch
            )
        })
        .cloned()
        .collect()
}

/// Every row of `lines` that is a command, checked against what the palette lists: the menu names
/// the same commands the palette does.
fn assert_the_palette_lists(lines: &[String], rows: &[(&str, Option<Command>)], listed: &str) {
    for (title, command) in rows {
        assert!(
            lines.iter().any(|line| line == title),
            "{title} in {lines:?}"
        );
        if let Some(command) = command {
            assert!(
                listed.contains(&command.label()),
                "{title}: the palette lists {}: {listed}",
                command.label()
            );
        }
    }
}

const fn file(action: FileAction) -> Option<Command> {
    Some(Command::File(action))
}

#[test]
fn a_picture_menu_lists_what_the_palette_offers_in_the_context_order() {
    let (_dir, mut harness, _) = picture();
    let listed = palette(&mut harness);
    right_click(&mut harness, at(300.0, 200.0));
    let lines = menu(&harness);
    assert_eq!(
        lines,
        [
            "Rotate Left",
            "Rotate Right",
            RULE,
            "Copy Path",
            RULE,
            "Open\u{2026}",
            "Show in Folder",
            "Get Info",
            RULE,
            "Export\u{2026}",
            "Share\u{2026}",
            RULE,
            "Rename\u{2026}",
            "Duplicate",
            "Move to Trash",
        ]
    );
    assert_the_palette_lists(
        &lines,
        &[
            ("Rotate Left", file(FileAction::RotateLeft)),
            ("Rotate Right", file(FileAction::RotateRight)),
            ("Copy Path", file(FileAction::CopyPath)),
            ("Show in Folder", file(FileAction::RevealInFolder)),
            ("Export\u{2026}", file(FileAction::Export)),
            ("Share\u{2026}", file(FileAction::Share)),
            ("Rename\u{2026}", file(FileAction::Rename)),
            ("Duplicate", file(FileAction::Duplicate)),
            ("Move to Trash", file(FileAction::MoveToTrash)),
        ],
        &listed,
    );
}

#[test]
fn picking_rotate_runs_it_and_closes_the_menu() {
    let (_dir, mut harness, requests) = picture();
    right_click(&mut harness, at(300.0, 200.0));
    let before = asked(&requests).len();
    let rotate = harness.centre(".ds-menu-item").expect("a first row");
    harness.send(Input::click(rotate));
    // The row blinks, the menu runs it and fades out, then it closes.
    harness.advance(std::time::Duration::from_secs(1));
    assert!(
        asked(&requests)[before..].is_empty(),
        "the turn waits in the window for a save"
    );
    assert_eq!(
        harness.count(".ds-titlebar-edited"),
        1,
        "the first row is Rotate Left, and the title bar says the picture is edited"
    );
    assert_eq!(
        harness.count(".ds-menu"),
        0,
        "the menu closed after the pick"
    );
}

#[test]
fn escape_closes_the_menu_and_runs_nothing() {
    let (_dir, mut harness, requests) = picture();
    right_click(&mut harness, at(300.0, 200.0));
    assert_eq!(harness.count(".ds-menu"), 1);
    let before = asked(&requests).len();
    harness.send(Input::key(ShortcutKey::Escape));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-menu"), 0);
    assert_eq!(asked(&requests).len(), before);
}

#[test]
fn a_click_outside_closes_the_menu() {
    let (_dir, mut harness, requests) = picture();
    right_click(&mut harness, at(300.0, 200.0));
    let before = asked(&requests).len();
    harness.send(Input::click(at(800.0, 550.0)));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-menu"), 0);
    assert_eq!(asked(&requests).len(), before);
}

#[test]
fn the_chrome_stays_while_the_menu_is_open_and_hides_after() {
    let (_dir, mut harness, _) = picture();
    // Idle long enough for the chrome to hide.
    harness.advance(std::time::Duration::from_secs(4));
    assert_eq!(
        harness.attr(".viewer-titlebar", "data-shown").as_deref(),
        Some("hidden")
    );
    right_click(&mut harness, at(300.0, 200.0));
    harness.advance(std::time::Duration::from_secs(4));
    assert_eq!(
        harness.attr(".viewer-titlebar", "data-shown").as_deref(),
        Some("visible"),
        "held by the open menu"
    );
    harness.send(Input::key(ShortcutKey::Escape));
    settle(&mut harness);
    harness.advance(std::time::Duration::from_secs(4));
    assert_eq!(
        harness.attr(".viewer-titlebar", "data-shown").as_deref(),
        Some("hidden"),
        "let go once the menu is closed"
    );
}

/// The menu key at each scale a desktop runs at: the menu opens at the middle of the content
/// (sliding up when it is too tall for the room below) and wholly inside the window.
#[test]
fn the_menu_key_opens_it_at_the_middle_of_the_content_on_screen_at_every_scale() {
    for scale in [100, 150, 200] {
        let (_dir, paths) = folder(&[("anyview-image", "quadrants.png", "quadrants.png")]);
        let wiring = Wiring {
            viewport: Some(Viewport {
                scale_percent: scale,
                ..VIEW
            }),
            ..Wiring::default()
        };
        let (mut harness, _, _) = wired(&paths, 0, Appearance::default(), wiring);
        settle(&mut harness);
        harness.send(Input::key(ShortcutKey::ContextMenu));
        settle(&mut harness);
        let rect = harness
            .rect(".ds-menu")
            .unwrap_or_else(|| panic!("{scale}%: the menu is not drawn"));
        let stage = harness.rect(".viewer-stage").expect("the stage");
        let middle = (
            stage.origin.x.0 + stage.size.width.0 / 2.0,
            stage.origin.y.0 + stage.size.height.0 / 2.0,
        );
        // A menu too tall for the room below slides up to stay 8 px inside the window (less
        // half a pixel: a fractional scale rounds the rows).
        let bottom = rect.origin.y.0 + rect.size.height.0;
        let slid = bottom >= stage.origin.y.0 + stage.size.height.0 - 8.5;
        let at_middle = (rect.origin.y.0 - middle.1).abs() <= 2.0;
        assert!(
            (rect.origin.x.0 - middle.0).abs() <= 2.0 && (at_middle || slid),
            "{scale}%: the menu's corner {:?} is at the middle {middle:?}",
            rect.origin
        );
        assert_eq!(
            harness.count(".ds-menu-scroll"),
            0,
            "{scale}%: a menu that fits the window shifts up whole, it does not scroll: {rect:?}"
        );
        assert!(
            rect.origin.x.0 >= 0.0
                && rect.origin.y.0 >= 0.0
                && rect.origin.x.0 + rect.size.width.0 <= VIEW.width as f32
                && bottom <= VIEW.height as f32,
            "{scale}%: the menu {rect:?} leaves the {}x{} window",
            VIEW.width,
            VIEW.height
        );
    }
}

#[test]
fn a_text_file_menu_has_no_picture_rows() {
    let dir = tempfile::tempdir().unwrap();
    let notes = text_file(dir.path(), "notes.txt", "word", 40);
    let (mut harness, _) = window(&[notes], 0, Appearance::default());
    settle(&mut harness);
    let listed = palette(&mut harness);
    right_click(&mut harness, at(300.0, 200.0));
    let lines = menu(&harness);
    assert_eq!(
        lines,
        [
            "Edit",
            RULE,
            "Copy Path",
            RULE,
            "Open\u{2026}",
            "Show in Folder",
            "Get Info",
            RULE,
            "Export\u{2026}",
            "Share\u{2026}",
            RULE,
            "Rename\u{2026}",
            "Duplicate",
            "Move to Trash",
        ]
    );
    for hidden in ["Rotate", "Play"] {
        assert!(!lines.iter().any(|line| line.contains(hidden)), "{lines:?}");
        assert!(!listed.contains(&format!("{hidden} left")), "{listed}");
    }
}

fn pdf() -> (tempfile::TempDir, Harness) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.pdf");
    std::fs::write(&path, pdf_fixture::fixture_bytes()).unwrap();
    let paths: Vec<PathBuf> = vec![std::fs::canonicalize(path).unwrap()];
    let (mut harness, _) = window(&paths, 0, Appearance::default());
    settle(&mut harness);
    (dir, harness)
}

#[test]
fn a_pdf_menu_rotates_the_page_and_has_the_files_actions() {
    let (_dir, mut harness) = pdf();
    let listed = palette(&mut harness);
    right_click(&mut harness, at(300.0, 200.0));
    let lines = menu(&harness);
    assert_eq!(
        lines,
        [
            "Rotate Left",
            "Rotate Right",
            RULE,
            "Copy Path",
            RULE,
            "Open\u{2026}",
            "Show in Folder",
            "Get Info",
            RULE,
            "Export\u{2026}",
            "Share\u{2026}",
            RULE,
            "Rename\u{2026}",
            "Duplicate",
            "Move to Trash",
        ]
    );
    assert_the_palette_lists(
        &lines,
        &[
            ("Rotate Left", file(FileAction::RotateLeft)),
            ("Export\u{2026}", file(FileAction::Export)),
        ],
        &listed,
    );
}

#[test]
fn picking_rotate_on_a_pdf_asks_the_host_to_turn_the_page_it_is_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.pdf");
    std::fs::write(&path, pdf_fixture::fixture_bytes()).unwrap();
    let paths: Vec<PathBuf> = vec![std::fs::canonicalize(path).unwrap()];
    let (mut harness, requests) = window(&paths, 0, Appearance::default());
    settle(&mut harness);
    right_click(&mut harness, at(300.0, 200.0));
    let before = asked(&requests).len();
    let rotate = harness.centre(".ds-menu-item").expect("a first row");
    harness.send(Input::click(rotate));
    harness.advance(std::time::Duration::from_secs(1));
    assert_eq!(
        asked(&requests)[before..],
        [HostRequest::Edit(EditRequest::on_page(
            Edit::Rotate(QuarterTurn::ThreeQuarter),
            anyview_core::PageIndex(0)
        ))],
        "the first row is Rotate Left, and it turns the first page"
    );
}

fn recording() -> (tempfile::TempDir, Harness, std::sync::Arc<FakePlayer>) {
    let (dir, paths) = folder(&[("anyview-media", "clip.mkv", "clip.mkv")]);
    let player = FakePlayer::answering(Answer::Plays);
    let wiring = Wiring {
        player: Some(std::sync::Arc::clone(&player)),
        ..Wiring::default()
    };
    let (mut harness, _, _) = wired(&paths, 0, Appearance::default(), wiring);
    settle(&mut harness);
    (dir, harness, player)
}

fn loaded(line: &FakeLine) {
    use anyview_core::{MediaLength, MediaTime, VideoPresence};
    use anyview_ui::{MediaNotice, PlayerEvent};
    line.say(&[
        MediaNotice::Player(PlayerEvent::Loaded {
            length: MediaLength(MediaTime::from_secs(100)),
        }),
        MediaNotice::Position(MediaTime::from_secs(10)),
        MediaNotice::Picture(VideoPresence::Present),
    ]);
}

#[test]
fn a_recordings_menu_starts_with_playback_and_frame_steps() {
    let (_dir, mut harness, player) = recording();
    loaded(&player.latest().unwrap());
    settle(&mut harness);
    let listed = palette(&mut harness);
    right_click(&mut harness, at(300.0, 200.0));
    let lines = menu(&harness);
    assert_eq!(
        &lines[..4],
        ["Play/Pause", "Previous Frame", "Next Frame", RULE],
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("Rotate")),
        "{lines:?}"
    );
    assert_the_palette_lists(
        &lines,
        &[
            (
                "Play/Pause",
                Some(Command::Stage(StageCommand::TogglePlayback)),
            ),
            (
                "Previous Frame",
                Some(Command::Stage(StageCommand::StepFrameBack)),
            ),
            (
                "Next Frame",
                Some(Command::Stage(StageCommand::StepFrameForward)),
            ),
        ],
        &listed,
    );
}

#[test]
fn a_player_that_cannot_step_frames_has_no_frame_rows_in_the_menu_or_the_palette() {
    use anyview_ui::{ControlOffer, MediaAbilities, MediaNotice};
    let (_dir, mut harness, player) = recording();
    let line = player.latest().unwrap();
    loaded(&line);
    line.say(&[MediaNotice::Abilities(MediaAbilities {
        speed: ControlOffer::Withheld,
        tracks: ControlOffer::Withheld,
        chapters: ControlOffer::Withheld,
        frame_step: ControlOffer::Withheld,
    })]);
    settle(&mut harness);
    let listed = palette(&mut harness);
    right_click(&mut harness, at(300.0, 200.0));
    let lines = menu(&harness);
    assert_eq!(&lines[..2], ["Play/Pause", RULE], "{lines:?}");
    for gone in ["Previous Frame", "Next Frame", "Speed Up", "Slow Down"] {
        assert!(
            !lines.iter().any(|line| line == gone),
            "{gone} in {lines:?}"
        );
        assert!(!listed.contains(gone), "{gone} in {listed}");
    }
}

#[test]
fn a_secondary_click_on_the_capsule_is_the_capsules_own() {
    let (_dir, mut harness, _) = picture();
    harness.send(Input::pointer_move(at(450.0, 300.0)));
    settle(&mut harness);
    let capsule = harness.centre(".anyview-capsule").expect("the capsule");
    right_click(&mut harness, capsule);
    assert_eq!(harness.count(".ds-menu"), 0);
}

#[test]
fn a_read_only_picture_has_no_edit_rows_in_the_menu_or_the_palette() {
    let (_dir, paths) = folder(&[("anyview-image", "quadrants.png", "quadrants.png")]);
    let wiring = Wiring {
        locks: Some(std::sync::Arc::new(support::Locks(paths.clone()))),
        ..Wiring::default()
    };
    let (mut harness, _, _) = wired(&paths, 0, Appearance::default(), wiring);
    settle(&mut harness);
    let listed = palette(&mut harness);
    right_click(&mut harness, at(300.0, 200.0));
    let lines = menu(&harness);
    assert_eq!(
        lines.first().map(String::as_str),
        Some("Copy Path"),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("Rotate")),
        "{lines:?}"
    );
    assert!(
        !listed.contains("Rotate"),
        "the palette hides the edits too: {listed}"
    );
    assert!(
        lines.contains(&"Duplicate".to_owned()),
        "a copy is still on offer: {lines:?}"
    );
}

/// A real hand moves a little between the press and the release. Blitz takes a held button's
/// movement past 2px for a selection drag and then sends no contextmenu event, so a picture (which
/// has nothing to select) must not start one.
#[test]
fn a_right_click_with_a_little_hand_movement_still_opens_the_menu() {
    let (_dir, mut harness, _) = picture();
    let from = at(300.0, 200.0);
    harness.send(Input::pointer_move(from));
    harness.send(Input::button_down(from, PointerButton::Secondary));
    harness.send(Input::pointer_move(at(304.0, 203.0)));
    harness.send(Input::button_up(at(304.0, 203.0), PointerButton::Secondary));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-menu"), 1);
}

/// A menu open when the window changes size closes, as a Mac's or GNOME's does, rather than being
/// left where it was placed for the old size; the window stays as it was otherwise.
#[test]
fn an_open_menu_closes_when_the_window_is_resized() {
    let (_dir, paths) = folder(&[("anyview-image", "quadrants.png", "quadrants.png")]);
    let (mut harness, _, _) = wired(&paths, 0, Appearance::default(), Wiring::default());
    settle(&mut harness);
    harness.send(Input::key(ShortcutKey::ContextMenu));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-menu"), 1, "the menu is open");
    harness.resize_window(ui_blitz::Extent::new(500, 360));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-menu"), 0, "the resize closed it");
    // And the menu opens again at the new size.
    harness.send(Input::key(ShortcutKey::ContextMenu));
    settle(&mut harness);
    assert_eq!(harness.count(".ds-menu"), 1, "it opens again");
}

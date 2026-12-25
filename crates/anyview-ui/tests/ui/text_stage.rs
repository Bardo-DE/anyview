//! The text stage under the harness: the keys scroll it, find (in the palette) marks its hits and steps through
//! them, and long lines wrap to the window's width.

use crate::support;

use std::path::{Path, PathBuf};
use std::time::Duration;
use support::{VIEW, Wiring, shot, window, wired};
use ui_components::prelude::{Appearance, Point, Px, ShortcutKey};
use ui_harness::{Harness, Input};

fn middle() -> Point {
    Point {
        x: Px(VIEW.width as f32 / 2.0),
        y: Px(VIEW.height as f32 / 2.0),
    }
}

fn file(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn numbered(lines: u32) -> String {
    (1..=lines)
        .map(|n| format!("row {n} of the file\n"))
        .collect()
}

fn settle(harness: &mut Harness) {
    harness.advance(Duration::from_millis(300));
}

fn press(harness: &mut Harness, key: ShortcutKey) {
    harness.send(Input::key(key));
    settle(harness);
}

fn chord(harness: &mut Harness, key: char) {
    harness.send(Input::chord(&[ShortcutKey::Super], ShortcutKey::Char(key)));
    settle(harness);
}

fn type_text(harness: &mut Harness, text: &str) {
    for c in text.chars() {
        harness.send(Input::key(ShortcutKey::Char(c)));
    }
    settle(harness);
}

fn save(harness: &mut Harness, name: &str) {
    if let Some(path) = shot(name) {
        harness.render().unwrap().save(path).unwrap();
    }
}

fn first_line(harness: &Harness) -> Option<u32> {
    harness.text_of(".viewer-lineno")?.trim().parse().ok()
}

fn open(body: &str) -> (tempfile::TempDir, Harness) {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path(), "notes.txt", body);
    let (mut harness, _) = window(&[path], 0, Appearance::default());
    settle(&mut harness);
    harness.send(Input::pointer_move(middle()));
    settle(&mut harness);
    (dir, harness)
}

#[test]
fn the_keys_scroll_a_text_by_line_by_page_and_to_its_ends() {
    let (_dir, mut harness) = open(&numbered(500));
    assert_eq!(first_line(&harness), Some(1));
    press(&mut harness, ShortcutKey::Down);
    assert_eq!(first_line(&harness), Some(2), "a line down");
    press(&mut harness, ShortcutKey::Up);
    assert_eq!(first_line(&harness), Some(1), "a line up");
    press(&mut harness, ShortcutKey::PageDown);
    let page = first_line(&harness).unwrap();
    assert!(
        page > 10 && page < 60,
        "a page is what fits the window: {page}"
    );
    press(&mut harness, ShortcutKey::PageDown);
    assert_eq!(
        first_line(&harness),
        Some(page + (page - 1)),
        "twice a page"
    );
    press(&mut harness, ShortcutKey::PageUp);
    assert_eq!(first_line(&harness), Some(page));
    press(&mut harness, ShortcutKey::End);
    let end = first_line(&harness).unwrap();
    assert!(
        end > 440 && end < 500,
        "the last page is at the bottom: {end}"
    );
    assert!(
        harness
            .text_of(".viewer-text")
            .unwrap()
            .contains("row 500 of the file"),
        "and the last line is on it"
    );
    press(&mut harness, ShortcutKey::Home);
    assert_eq!(first_line(&harness), Some(1));
}

fn capsule(harness: &Harness) -> String {
    harness.text_of(".anyview-capsule").unwrap_or_default()
}

#[test]
fn find_lives_in_the_palette_marks_the_hits_behind_it_and_enter_jumps_and_leaves_them_to_step() {
    let body: String = (1..=300)
        .map(|n| {
            if n % 50 == 0 {
                format!("row {n} has the needle in it\n")
            } else {
                format!("row {n} is hay\n")
            }
        })
        .collect();
    let (_dir, mut harness) = open(&body);
    assert_eq!(
        harness.count(".ds-palette"),
        0,
        "nothing until it is asked for"
    );
    chord(&mut harness, 'f');
    assert_eq!(
        harness.count(".ds-palette"),
        1,
        "command F brings the palette"
    );
    type_text(&mut harness, "needle");
    let listed = harness.text_of(".ds-palette").unwrap_or_default();
    assert!(
        listed.contains("In This File")
            && listed.contains("Line 50")
            && listed.contains("Line 300"),
        "the hits are listed with their lines, before the commands: {listed}"
    );
    assert!(
        harness.count(".viewer-hit") >= 1,
        "the hit is marked behind the palette"
    );
    assert_eq!(
        harness.count(".viewer-hit-current"),
        1,
        "and one is the current"
    );
    let first = first_line(&harness).unwrap();
    assert!(first <= 50, "the first hit is on screen from row {first}");
    save(&mut harness, "find.png");
    press(&mut harness, ShortcutKey::Down);
    let second = first_line(&harness).unwrap();
    assert!(
        second > first,
        "moving the highlight to the next hit moved the view: {first} then {second}"
    );
    press(&mut harness, ShortcutKey::Enter);
    assert_eq!(harness.count(".ds-palette"), 0, "Enter jumps and closes");
    assert!(harness.count(".viewer-hit") >= 1, "the hits stay marked");
    assert!(
        capsule(&harness).contains("2 of 6"),
        "the capsule says where the reader is: {}",
        capsule(&harness)
    );
    chord(&mut harness, 'g');
    assert!(
        capsule(&harness).contains("3 of 6"),
        "command G steps to the next: {}",
        capsule(&harness)
    );
    harness.send(Input::chord(
        &[ShortcutKey::Super, ShortcutKey::Shift],
        ShortcutKey::Char('g'),
    ));
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("2 of 6"),
        "and shift command G steps back: {}",
        capsule(&harness)
    );
    press(&mut harness, ShortcutKey::Escape);
    assert_eq!(harness.count(".viewer-hit"), 0, "Esc puts the find away");
}

#[test]
fn escape_in_the_find_palette_clears_the_marks_and_a_find_with_no_match_says_so() {
    let (_dir, mut harness) = open(&numbered(40));
    chord(&mut harness, 'f');
    // `w` toggles wrapping and `v` the source view, and `0` zooms: none of them while typing.
    type_text(&mut harness, "wv0");
    assert!(
        harness
            .text_of(".ds-palette")
            .unwrap_or_default()
            .contains("No matches"),
        "nothing in the file is named so"
    );
    assert_eq!(harness.count(".viewer-hit"), 0);
    assert_eq!(
        harness.attr(".viewer-line", "data-wrap").as_deref(),
        Some("on"),
        "w did not toggle wrapping"
    );
    press(&mut harness, ShortcutKey::Escape);
    assert_eq!(harness.count(".ds-palette"), 0, "Esc closes it");
    chord(&mut harness, 'f');
    type_text(&mut harness, "row 7");
    assert!(harness.count(".viewer-hit") >= 1, "a phrase is found");
    press(&mut harness, ShortcutKey::Escape);
    assert_eq!(harness.count(".viewer-hit"), 0, "and Esc clears its marks");
}

#[test]
fn a_long_line_wraps_to_the_window_when_wrap_is_on_and_runs_on_when_it_is_off() {
    let long = "word ".repeat(120);
    let (_dir, mut harness) = open(&format!("{long}\nshort\n"));
    let row = |harness: &Harness| harness.rect(".viewer-line").unwrap().size.height.0;
    assert_eq!(
        harness.attr(".viewer-line", "data-wrap").as_deref(),
        Some("on")
    );
    let wrapped = row(&harness);
    save(&mut harness, "wrapped.png");
    assert!(
        wrapped > 3.0 * 20.0,
        "600 characters take several rows in a 900 px window: {wrapped}"
    );
    press(&mut harness, ShortcutKey::Char('w'));
    assert_eq!(
        harness.attr(".viewer-line", "data-wrap").as_deref(),
        Some("off")
    );
    let single = row(&harness);
    assert!(
        (single - 20.0).abs() < 1.0,
        "with wrap off the line is one row: {single}"
    );
}

/// The bytes of the save the window asked of its host last, if it asked.
fn saved_bytes(requests: &support::Requests) -> Option<Vec<u8>> {
    requests.lock().unwrap().iter().rev().find_map(|request| {
        if let anyview_ui::HostRequest::SaveText(save) = request {
            Some(save.clone().into_bytes())
        } else {
            None
        }
    })
}

#[test]
fn a_text_is_edited_in_place_saved_and_asked_about_before_the_window_closes() {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path(), "notes.txt", "hello\nworld\n");
    let (mut harness, requests, edge) = wired(
        std::slice::from_ref(&path),
        0,
        Appearance::default(),
        Wiring::default(),
    );
    settle(&mut harness);
    harness.send(Input::pointer_move(middle()));
    settle(&mut harness);
    // Return edits; the text is read and the surface has the keyboard.
    press(&mut harness, ShortcutKey::Enter);
    assert_eq!(
        harness.count(".ds-edit"),
        1,
        "the lines are an edit surface now"
    );
    assert_eq!(
        harness.count(".ds-titlebar-edited"),
        0,
        "nothing is changed yet"
    );
    type_text(&mut harness, "x");
    assert_eq!(
        harness.count(".ds-titlebar-edited"),
        1,
        "the title bar's dot says there are unsaved changes"
    );
    assert_eq!(
        harness.text_of(".viewer-code").as_deref(),
        Some("xhello"),
        "typed at the caret"
    );
    chord(&mut harness, 's');
    assert_eq!(
        saved_bytes(&requests).as_deref(),
        Some(&b"xhello\nworld\n"[..]),
        "command S asks the host to write the text, line endings and all"
    );
    // The host wrote it and says so: the dot goes.
    edge.saved(
        anyview_core::FilePath::new(&path).unwrap(),
        anyview_ui::SaveEnd::Written,
    );
    settle(&mut harness);
    assert_eq!(harness.count(".ds-titlebar-edited"), 0, "saved");
    // Another change, and the window will not close on it without asking.
    type_text(&mut harness, "y");
    assert_eq!(harness.count(".ds-titlebar-edited"), 1);
    chord(&mut harness, 'w');
    assert!(
        harness
            .html()
            .contains("Do you want to save the changes made to"),
        "closing asks what to do with the changes"
    );
    press(&mut harness, ShortcutKey::Escape);
    assert!(
        !harness
            .html()
            .contains("Do you want to save the changes made to"),
        "Cancel keeps the person where they were"
    );
    assert_eq!(harness.count(".ds-edit"), 1, "still editing");
}

#[test]
fn a_tab_is_drawn_as_spaces_to_the_next_stop_in_the_source_and_in_the_editor() {
    let (_dir, mut harness) = open("a\tb\n\tx\n");
    let shown = harness.text_of(".viewer-text").unwrap();
    assert!(
        shown.contains("a   b"),
        "to the next stop of four: {shown:?}"
    );
    assert!(!shown.contains('\t'), "no tab is left to draw as a box");
    press(&mut harness, ShortcutKey::Enter);
    assert_eq!(harness.count(".ds-edit"), 1, "editing");
    let edited = harness.text_of(".viewer-code").unwrap();
    assert_eq!(edited, "a   b", "the editor draws it the same way");
}

#[test]
fn an_empty_file_says_so_and_can_still_be_edited_and_blank_text_is_text() {
    let (_dir, mut harness) = open("");
    let said = harness.text_of(".viewer-failed").unwrap_or_default();
    assert!(said.contains("This file is empty"), "{said:?}");
    assert_eq!(harness.count(".viewer-line"), 0, "no lines are drawn");
    press(&mut harness, ShortcutKey::Enter);
    assert_eq!(harness.count(".ds-edit"), 1, "an empty editor opens");
    assert_eq!(
        harness.count(".viewer-failed"),
        0,
        "the state gives way to it"
    );
    let (_dir, harness) = open("  \n");
    assert_eq!(harness.count(".viewer-failed"), 0, "spaces are text");
    assert!(harness.count(".viewer-line") > 0, "and are drawn as lines");
}

#[test]
fn zoom_scales_the_lines_of_a_text_and_what_a_page_holds_and_actual_size_returns() {
    let height = |harness: &Harness| harness.rect(".viewer-line").unwrap().size.height.0;
    // name, keys pressed, the line height in pixels (20 at actual size)
    const CASES: &[(&str, &[char], f32)] = &[
        ("untouched", &[], 20.0),
        ("in", &['+'], 25.0),
        ("in twice", &['+', '+'], 30.0),
        ("out", &['-'], 15.0),
        (
            "out past the floor stops at half",
            &['-', '-', '-', '-', '-'],
            10.0,
        ),
        ("in past the top stops at three times", &['+'; 9], 60.0),
        ("in and back to actual size", &['+', '+', '0'], 20.0),
    ];
    for (name, keys, want) in CASES {
        let (_dir, mut harness) = open(&numbered(500));
        for key in *keys {
            press(&mut harness, ShortcutKey::Char(*key));
        }
        let got = height(&harness);
        assert!(
            (got - want).abs() < 1.0,
            "{name}: a line is {got} px, wanted {want}"
        );
    }
    // A page holds fewer lines when the lines are larger, and a page step moves by what it holds.
    let page = |keys: &[char]| {
        let (_dir, mut harness) = open(&numbered(500));
        for key in keys {
            press(&mut harness, ShortcutKey::Char(*key));
        }
        press(&mut harness, ShortcutKey::PageDown);
        first_line(&harness).unwrap()
    };
    assert!(
        page(&['+', '+']) < page(&[]),
        "zoomed in, a page is shorter"
    );
    assert!(
        page(&['-', '-']) > page(&[]),
        "zoomed out, a page is longer"
    );
}

#[test]
fn a_second_find_over_a_find_selects_its_text_so_the_next_key_replaces_it() {
    let (_dir, mut harness) = open(&numbered(40));
    chord(&mut harness, 'f');
    type_text(&mut harness, "row 1");
    chord(&mut harness, 'f');
    type_text(&mut harness, "x");
    assert_eq!(
        harness.attr(".ds-palette input", "value").as_deref(),
        Some("x"),
        "typing after the second command F replaced the text"
    );
}

#[test]
fn the_find_palette_echoes_no_chip_for_each_word_of_the_query() {
    let (_dir, mut harness) = open(&numbered(40));
    chord(&mut harness, 'f');
    type_text(&mut harness, "row of the file");
    assert_eq!(harness.count(".ds-text-field-tokens"), 0);
}

#[test]
fn two_hits_on_one_line_are_two_rows_that_say_where_on_the_line_they_are() {
    let (_dir, mut harness) = open("the cat and the cat\nnothing\n");
    chord(&mut harness, 'f');
    type_text(&mut harness, "cat");
    let listed = harness.text_of(".ds-palette").unwrap_or_default();
    assert!(
        listed.contains("Line 1, column 5") && listed.contains("Line 1, column 17"),
        "{listed}"
    );
}

/// A Markdown file with the word "cat" twice in its page.
const PAGE: &str = "# Title\n\nthe cat sat\n\nanother cat\n";

fn open_markdown() -> (tempfile::TempDir, Harness) {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path(), "readme.md", PAGE);
    let (mut harness, _) = window(&[path], 0, Appearance::default());
    settle(&mut harness);
    harness.send(Input::pointer_move(middle()));
    settle(&mut harness);
    (dir, harness)
}

fn view_of(harness: &Harness) -> Option<String> {
    harness.attr(".viewer-text", "data-view")
}

fn page_has_marks(harness: &Harness) -> bool {
    harness
        .attr(".viewer-frame", "srcdoc")
        .is_some_and(|page| page.contains("<mark"))
}

#[test]
fn find_in_a_markdown_page_searches_the_page_and_marks_it_there_without_leaving_it() {
    let (_dir, mut harness) = open_markdown();
    assert_eq!(view_of(&harness).as_deref(), Some("rendered"));
    chord(&mut harness, 'f');
    type_text(&mut harness, "cat");
    assert_eq!(
        view_of(&harness).as_deref(),
        Some("rendered"),
        "find does not turn the page into its source"
    );
    let listed = harness.text_of(".ds-palette").unwrap_or_default();
    assert!(
        listed.contains("In This File") && listed.contains("the cat sat"),
        "the hits are the page's words: {listed}"
    );
    assert!(page_has_marks(&harness), "the hits are marked in the page");
    press(&mut harness, ShortcutKey::Enter);
    assert!(
        capsule(&harness).contains("1 of 2"),
        "the page's two: {}",
        capsule(&harness)
    );
    chord(&mut harness, 'g');
    assert!(
        capsule(&harness).contains("2 of 2"),
        "{}",
        capsule(&harness)
    );
    assert_eq!(view_of(&harness).as_deref(), Some("rendered"));
    press(&mut harness, ShortcutKey::Escape);
    assert!(!page_has_marks(&harness), "Esc puts the marks away");
}

#[test]
fn the_source_a_person_chose_stays_the_source_when_they_find() {
    let (_dir, mut harness) = open_markdown();
    press(&mut harness, ShortcutKey::Char('v'));
    assert_eq!(view_of(&harness).as_deref(), Some("source"));
    chord(&mut harness, 'f');
    type_text(&mut harness, "cat");
    assert_eq!(view_of(&harness).as_deref(), Some("source"));
    assert!(harness.count(".viewer-hit") >= 1, "its lines are marked");
}

/// A Markdown page whose second "cat" is far below the first screen.
fn long_page() -> String {
    let mut page = String::from("# Title\n\nthe first cat\n\n");
    for n in 1..=80 {
        page.push_str(&format!("A paragraph of filler, number {n}.\n\n"));
    }
    page.push_str("the last cat\n");
    page
}

#[test]
fn stepping_to_a_hit_below_the_fold_of_a_markdown_page_scrolls_the_page_to_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = file(dir.path(), "long.md", &long_page());
    let (mut harness, _) = window(&[path], 0, Appearance::default());
    settle(&mut harness);
    harness.send(Input::pointer_move(middle()));
    settle(&mut harness);
    chord(&mut harness, 'f');
    type_text(&mut harness, "cat");
    press(&mut harness, ShortcutKey::Enter);
    // The current hit's mark, seen from the window, is inside the frame and not past its end.
    let in_frame = |harness: &Harness| {
        let (Some(room), Some(at)) = (
            harness.rect(".viewer-frame"),
            harness
                .frame(".viewer-frame")
                .and_then(|frame| frame.centre("mark[data-current]")),
        ) else {
            return false;
        };
        at.y.0 >= room.origin.y.0 && at.y.0 <= room.origin.y.0 + room.size.height.0
    };
    assert!(in_frame(&harness), "the first hit is on the first screen");
    chord(&mut harness, 'g');
    settle(&mut harness);
    assert!(
        capsule(&harness).contains("2 of 2"),
        "{}",
        capsule(&harness)
    );
    assert!(in_frame(&harness), "the page scrolled to the last hit");
}

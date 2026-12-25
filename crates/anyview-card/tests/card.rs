//! The card in a window, for a page of every shape.

use anyview::{Page, Size, View};
use anyview_card::{Card, Form};
use dioxus::prelude::*;
use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;
use ui_components::components::fields::fact_list::Fact;
use ui_components::prelude::ShortcutKey;
use ui_components::prelude::{Appearance, Ds, Material};
use ui_harness::{Backdrop, Backend, Clock, Harness, HarnessConfig, Input, Viewport};

const VIEW: Viewport = Viewport {
    width: 360,
    height: 400,
    scale_percent: 100,
};

#[derive(Clone)]
struct Shown {
    page: Option<Arc<Page>>,
    facts: Vec<Fact>,
    form: Form,
}

/// The card inside something that listens for keys, as a program's root does.
fn app() -> Element {
    let Shown { page, facts, form } = use_context();
    rsx! {
        Ds {
            appearance: Appearance::default(),
            material: Material::Window,
            div { style: "width:100%; height:100vh", onkeydown: move |_| {},
                Card { name: "x.y", page, facts, form }
            }
        }
    }
}

fn page(name: &str, bytes: &[u8]) -> Option<Arc<Page>> {
    let mut view = View::options()
        .name(name)
        .read(Cursor::new(bytes.to_vec()))
        .expect("the example opens");
    let page = view.page(0, Size::new(100, 100));
    Some(Arc::new(page.expect("it has a page")))
}

fn window(page: Option<Arc<Page>>, facts: Vec<Fact>) -> Harness {
    in_form(Form::Pane, page, facts)
}

fn in_form(form: Form, page: Option<Arc<Page>>, facts: Vec<Fact>) -> Harness {
    Harness::new(
        app,
        HarnessConfig::new(VIEW)
            .with_clock(Clock::Virtual)
            .with_context(Shown { page, facts, form }),
    )
}

/// A picture whose left half is red and whose right half is blue.
fn halves() -> Vec<u8> {
    let picture = image::RgbImage::from_fn(40, 20, |x, _| {
        image::Rgb(if x < 20 { [255, 0, 0] } else { [0, 0, 255] })
    });
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("a picture is written");
    png.into_inner()
}

#[test]
fn every_shape_is_drawn_and_says_which_it_is() {
    for (name, bytes, shape, holds) in [
        (
            "a.txt",
            &b"bread\n\nmilk"[..],
            "text",
            &["bread", "milk"][..],
        ),
        (
            "a.csv",
            b"bread,2\nmilk,3",
            "table",
            &["bread", "2", "milk", "3"],
        ),
        ("a.json", b"{\"item\": [1, 2]}", "tree", &["item", "[2]"]),
        (
            "a.zip",
            include_bytes!("one.zip"),
            "list",
            &["menu.txt", "5 B"],
        ),
    ] {
        let window = window(page(name, bytes), Vec::new());
        let attr = |name| window.attr(".anyview-pane", name);
        assert_eq!(attr("data-body").as_deref(), Some(shape));
        assert_eq!(attr("aria-label").as_deref(), Some("x.y preview"));
        let text = window.text_of(".anyview-pane-media").unwrap_or_default();
        for word in holds {
            assert!(text.contains(word), "{name}: {word} in {text:?}");
        }
        assert_eq!(window.count(".anyview-pane-facts"), 0, "{name}");
    }
}

#[test]
fn a_file_with_no_page_is_a_glyph_over_its_facts() {
    let window = window(None, vec![Fact::new("Kind", "Sound")]);
    assert_eq!(
        window.attr(".anyview-pane", "data-body").as_deref(),
        Some("none")
    );
    assert_eq!(window.count(".anyview-pane-media svg"), 1);
    let facts = window.text_of(".anyview-pane-facts").unwrap_or_default();
    assert!(
        facts.contains("Kind") && facts.contains("Sound"),
        "{facts:?}"
    );
}

#[test]
fn what_a_file_says_is_text_and_never_markup() {
    let window = window(page("a.txt", b"<img src=x>"), Vec::new());
    assert_eq!(window.count(".anyview-pane img"), 0);
    let text = window.text_of(".anyview-line");
    assert_eq!(text.as_deref(), Some("<img src=x>"));
}

/// The facts keep their room however much there is to draw above them.
#[test]
fn a_long_page_leaves_the_facts_in_the_box() {
    let rows = "a cell,another\n".repeat(500);
    for name in ["a.csv", "a.txt"] {
        let window = window(
            page(name, rows.as_bytes()),
            vec![Fact::new("Kind", "Table")],
        );
        let facts = window.rect(".anyview-pane-facts").expect("facts are drawn");
        let bottom = facts.origin.y.0 + facts.size.height.0;
        assert!(
            facts.size.height.0 > 0.0 && bottom <= 400.0,
            "{name}: {facts:?}"
        );
    }
}

/// Two hundred lines, each far wider than the card.
fn long_text() -> String {
    (0..200)
        .map(|at| format!("line {at} {}\n", "across ".repeat(30)))
        .collect()
}

/// Two hundred rows of six columns, wider together than the card.
fn long_table() -> String {
    (0..200).map(|at| format!("row {at},b,c,d,e,f\n")).collect()
}

/// Where the first element matching `selector` starts, which moves back as its box scrolls.
fn start(window: &Harness, selector: &str) -> (f32, f32) {
    let at = window.rect(selector).expect("it is drawn").origin;
    (at.x.0, at.y.0)
}

#[test]
fn a_long_text_and_a_long_table_fill_the_pane_and_scroll_both_ways() {
    for (name, text, content) in [
        ("a.txt", long_text(), ".anyview-lines"),
        ("a.csv", long_table(), ".anyview-grid"),
    ] {
        let mut window = window(page(name, text.as_bytes()), Vec::new());
        let area = window.rect(".anyview-scroll").expect("a box to scroll");
        let tall = area.size.height.0;
        assert!(tall > 300.0 && tall <= 400.0, "{name}: {area:?}");
        let at = window.centre(".anyview-scroll").expect("it is drawn");
        let wait = Duration::from_millis(600);

        let before = start(&window, content);
        window.send(Input::detents(at, 0.0, -3.0));
        window.advance(wait);
        let wheeled = start(&window, content);
        assert!(wheeled.1 < before.1, "{name}: the wheel goes down");
        window.send(Input::detents(at, -3.0, 0.0));
        window.advance(wait);
        assert!(start(&window, content).0 < before.0, "{name}: and across");

        window.send(Input::click(at));
        assert!(window.focus_of(".anyview-scroll"), "{name}: takes the keys");
        let clicked = start(&window, content);
        window.send(Input::key(ShortcutKey::PageDown));
        window.advance(wait);
        let paged = start(&window, content);
        assert!(clicked.1 - paged.1 > tall / 2.0, "{name}: PageDown");
        window.send(Input::key(ShortcutKey::Home));
        window.advance(wait);
        assert_eq!(start(&window, content).1, before.1, "{name}: Home");
        window.send(Input::key(ShortcutKey::End));
        window.advance(wait);
        assert!(start(&window, content).1 < paged.1, "{name}: End");
    }
}

#[test]
fn a_page_cut_at_a_limit_says_so_and_a_whole_one_does_not() {
    let many_lines = "a line\n".repeat(3_000);
    let many_rows = "a cell,another\n".repeat(600);
    for (name, text, is_cut) in [
        ("a.txt", long_text(), false),
        ("b.txt", many_lines, true),
        ("a.csv", long_table(), false),
        ("b.csv", many_rows, true),
        ("c.csv", format!("a,{}\n", "x".repeat(100)), false),
        ("d.csv", format!("a,{}\n", "x".repeat(101)), true),
        ("a.json", format!("{{\"{}\": 1}}", "k".repeat(101)), true),
        (
            "b.json",
            format!("{{\"k\": \"{}\"}}", "v".repeat(101)),
            true,
        ),
        ("c.json", "{\"k\": [1, 2]}".to_owned(), false),
    ] {
        let window = window(page(name, text.as_bytes()), Vec::new());
        assert_eq!(window.count(".anyview-cut"), usize::from(is_cut), "{name}");
    }
}

#[test]
fn a_thumbnail_keeps_its_cut() {
    let mut window = in_form(
        Form::Thumbnail,
        page("a.txt", long_text().as_bytes()),
        Vec::new(),
    );
    assert_eq!(window.count(".anyview-scroll"), 0);
    assert_eq!(window.count(".anyview-cut"), 0);
    assert_eq!(window.count(".anyview-line"), 60);
    let at = window.centre(".anyview-pane-media").expect("it is drawn");
    let before = start(&window, ".anyview-line");
    window.send(Input::detents(at, 0.0, -3.0));
    window.advance(Duration::from_millis(600));
    assert_eq!(start(&window, ".anyview-line"), before);
}

#[test]
fn a_thumbnail_of_rows_takes_no_key_and_no_click() {
    for (name, bytes) in [
        ("a.csv", &b"bread,2\nmilk,3"[..]),
        ("a.json", b"{\"item\": [1, 2]}"),
        ("a.zip", include_bytes!("one.zip")),
    ] {
        let mut window = in_form(Form::Thumbnail, page(name, bytes), Vec::new());
        assert_eq!(window.count(".anyview-grid"), 1, "{name}");
        assert_eq!(
            window.count(".anyview-pane [tabindex], .anyview-pane button"),
            0,
            "{name}"
        );
        let at = window.centre(".anyview-grid").expect("it is drawn");
        for input in [
            Input::key(ShortcutKey::Tab),
            Input::key(ShortcutKey::Down),
            Input::click(at),
        ] {
            window.send(input);
            window.advance(Duration::from_millis(100));
            let taken = window.with_doc(|doc| {
                let inside = doc
                    .query_selector_all(".anyview-pane, .anyview-pane *")
                    .expect("a selector");
                doc.get_focussed_node_id()
                    .is_some_and(|focused| inside.contains(&focused))
            });
            assert!(!taken, "{name}");
        }
    }
}

/// Passes without looking where there is no graphics device to draw with.
#[test]
fn a_picture_is_drawn_whole_and_in_its_own_colours() {
    let shown = Shown {
        page: page("a.png", &halves()),
        facts: Vec::new(),
        form: Form::Pane,
    };
    let config = HarnessConfig::new(VIEW)
        .with_backend(Backend::Hybrid)
        .with_context(shown);
    let mut window = match Harness::try_new(app, config) {
        Ok(window) => window,
        Err(why) => return eprintln!("not looked at: {why}"),
    };
    // The device comes with the first frame, the picture with the second.
    window.render_over(Backdrop::Clear).expect("a frame");
    let frame = window.render_over(Backdrop::Clear).expect("a frame");
    let state = window.attr(".anyview-picture", "data-state");
    assert_eq!(state.as_deref(), Some("ready"));
    let at = window.rect(".anyview-picture").expect("it is drawn");
    let middle = at.origin.y.0 + at.size.height.0 / 2.0;
    let colour = |part: f32| {
        let x = at.origin.x.0 + at.size.width.0 * part;
        frame.get_pixel(x as u32, middle as u32).0
    };
    assert_eq!(colour(0.25), [255, 0, 0, 255]);
    assert_eq!(colour(0.75), [0, 0, 255, 255]);
}

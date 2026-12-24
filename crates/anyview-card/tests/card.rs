//! The card in a window, for a page of every shape.

use anyview::{Page, Size, View};
use anyview_card::Card;
use dioxus::prelude::*;
use std::io::Cursor;
use std::sync::Arc;
use ui_components::components::fields::fact_list::Fact;
use ui_components::prelude::{Appearance, Ds, Material};
use ui_harness::{Backdrop, Backend, Harness, HarnessConfig, Viewport};

const VIEW: Viewport = Viewport {
    width: 360,
    height: 400,
    scale_percent: 100,
};

#[derive(Clone)]
struct Shown {
    page: Option<Arc<Page>>,
    facts: Vec<Fact>,
}

fn app() -> Element {
    let Shown { page, facts } = use_context();
    rsx! {
        Ds {
            appearance: Appearance::default(),
            material: Material::Window,
            Card { name: "x.y", page, facts }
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
    Harness::new(
        app,
        HarnessConfig::new(VIEW).with_context(Shown { page, facts }),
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

/// Passes without looking where there is no graphics device to draw with.
#[test]
fn a_picture_is_drawn_whole_and_in_its_own_colours() {
    let shown = Shown {
        page: page("a.png", &halves()),
        facts: Vec::new(),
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

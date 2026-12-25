//! The pane drawn: server-side renders of each body, the markup and stylesheet held to the UI
//! kit's coherence rules, and behaviour through `ui_harness`'s real Blitz document.

#![cfg(feature = "pane")]

use crate::support;

use anyview_core::FormatKind;
use anyview_peek::{AnyPeeked, Body, Card, PageLook, PdfPeeked, STYLE, peek};
use anyview_text::{TokenClass, TokenLine, TokenSpan};
use dioxus::prelude::*;
use std::sync::{Arc, OnceLock};
use support::{Home, fixture, pane_budget};
use ui_components::assembly::ds::Inject;
use ui_components::prelude::{Appearance, Ds, Material, Word};
use ui_harness::{Backdrop, Harness, HarnessConfig, Viewport};
use ui_lint::{LintConfig, Profile, Rule, assert_clean, markup};

fn peeked(home: Home, name: &str) -> Arc<AnyPeeked> {
    let (src, sniffed) = fixture(home, name);
    Arc::new(peek(&src, &sniffed, &pane_budget()))
}

/// A PDF page with a made-up raster, so the markup does not hold pdfrum's pixels.
fn page() -> Arc<AnyPeeked> {
    let mut page = (*peeked(Home::Own, "hello.pdf")).clone();
    page.body = Body::Page(PdfPeeked {
        page: PageLook::Drawn {
            source: "data:image/png;base64,AAAA".to_owned(),
            width: 300,
            height: 200,
        },
    });
    Arc::new(page)
}

/// A code body with one span of every token class, so the stylesheet is held to cover them all.
fn every_token_class() -> Arc<AnyPeeked> {
    let mut code = (*peeked(Home::Text, "sample.rs")).clone();
    let spans = TokenClass::ALL
        .iter()
        .map(|class| TokenSpan {
            class: *class,
            text: class.slug().to_owned(),
        })
        .collect();
    let Body::Code(body) = &mut code.body else {
        panic!("a Rust file peeks to a Code body");
    };
    body.lines = vec![TokenLine {
        number: anyview_core::LineIndex(0),
        spans,
    }];
    Arc::new(code)
}

#[derive(Props, Clone, PartialEq)]
struct Setup {
    peeked: Arc<AnyPeeked>,
}

#[allow(non_snake_case, reason = "a Dioxus component is named in CamelCase")]
fn Root(setup: Setup) -> Element {
    rsx! {
        Ds {
            appearance: Appearance::default(),
            material: Material::Window,
            stylesheet: Inject::Host,
            Card { peeked: setup.peeked }
        }
    }
}

/// The whole page's markup.
fn render(peeked: &Arc<AnyPeeked>) -> String {
    let mut dom = VirtualDom::new_with_props(
        Root,
        Setup {
            peeked: Arc::clone(peeked),
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The pane alone: from its opening tag to the close of its facts list, its last child.
fn pane(peeked: &Arc<AnyPeeked>) -> String {
    let html = render(peeked);
    let start = html.find("<div class=\"anyview-pane").unwrap();
    let end = html.rfind("</dl>").unwrap() + "</dl>".len();
    html[start..end].to_owned()
}

/// Every body the pane draws, peeked once for the whole binary: the renders, the lint and the two
/// harness tests all look at the same ones.
fn body(name: &str) -> Arc<AnyPeeked> {
    static BODIES: OnceLock<Vec<(&str, Arc<AnyPeeked>)>> = OnceLock::new();
    let all = BODIES.get_or_init(|| {
        vec![
            ("picture", peeked(Home::Image, "quadrants.png")),
            ("page", page()),
            ("plain", peeked(Home::Text, "notes.txt")),
            ("code", peeked(Home::Text, "sample.rs")),
            ("every token class", every_token_class()),
            ("table", peeked(Home::Text, "people.csv")),
            ("tree", peeked(Home::Text, "config.json")),
            ("markdown", peeked(Home::Text, "readme.md")),
            ("archive", archive()),
            ("font", peeked(Home::Font, "blocks.ttf")),
            ("font-fallback", peeked(Home::Font, "circled.ttf")),
            ("unavailable", pdf_over_budget()),
            ("facts", facts_only()),
        ]
    });
    Arc::clone(
        &all.iter()
            .find(|(known, _)| *known == name)
            .unwrap_or_else(|| panic!("no body called {name}"))
            .1,
    )
}

#[test]
fn each_body_is_drawn_with_its_title_and_facts() {
    // name; the facts row is a kind without a back end, a plate and facts
    let names = [
        "picture",
        "page",
        "plain",
        "code",
        "table",
        "tree",
        "archive",
        "font",
        "font-fallback",
        "unavailable",
        "facts",
    ];
    assert_eq!(body("facts").kind, FormatKind::Other);
    for name in names {
        let html = pane(&body(name));
        for part in ["anyview-pane-title", "ds-fact-list"] {
            assert!(html.contains(part), "{name}: no {part} in {html}");
        }
    }
}

/// A zip of a folder and two files, peeked.
fn archive() -> Arc<AnyPeeked> {
    let dir = tempfile::tempdir().unwrap();
    let (src, sniffed) = support::zip_on_disk(
        dir.path(),
        &[
            ("docs/", ""),
            ("docs/readme.txt", "hello archive"),
            ("data.bin", "0123456789"),
        ],
    );
    Arc::new(peek(&src, &sniffed, &pane_budget()))
}

/// A file the peek refuses, so the pane shows the reason.
fn pdf_over_budget() -> Arc<AnyPeeked> {
    let (src, sniffed) = fixture(Home::Own, "hello.pdf");
    Arc::new(peek(&src, &sniffed, &support::budget(100, 1_000_000)))
}

/// The kinds with no body of their own: facts under a plate.
fn facts_only() -> Arc<AnyPeeked> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("blob.bin");
    std::fs::write(&path, b"\x7fELF\x02\x01\x01\0\0\0\0\0\0\0\0\0").unwrap();
    let (src, sniffed) = support::on_disk(&path, 0);
    Arc::new(peek(&src, &sniffed, &pane_budget()))
}

#[test]
fn the_stylesheet_uses_design_system_tokens_only() {
    assert_clean(
        STYLE,
        &LintConfig {
            profile: Profile::Strict,
            ..LintConfig::new(&ui_components::kits())
        },
    );
}

/// The UI kit's `TextureLayer` carries `ds-texture-layer` and styles itself inline, so its own class has
/// no rule: the UI kit's markup lint flags the UI kit's own component (FINDINGS: open item for the UI kit).
fn is_texture_layer(offence: &ui_lint::Offence) -> bool {
    offence.selector == "object.ds-texture-layer"
}

#[test]
fn every_class_the_pane_draws_is_styled_and_nothing_is_raw_markup() {
    let css = format!("{}\n{STYLE}", ui_components::stylesheet());
    let all = [
        "picture",
        "page",
        "plain",
        "every token class",
        "table",
        "tree",
        "markdown",
        "archive",
        "font",
        "facts",
        "unavailable",
    ]
    .map(body);
    for peeked in &all {
        let html = render(peeked);
        let offences = markup(&html, &css, &LintConfig::new(&ui_components::kits()));
        let wrong: Vec<_> = offences
            .iter()
            .filter(|offence| {
                matches!(
                    offence.rule,
                    Rule::UnstyledClass | Rule::RawMarkup | Rule::HexColour | Rule::RawDuration
                ) && !is_texture_layer(offence)
            })
            .collect();
        assert!(wrong.is_empty(), "{}: {wrong:#?}", peeked.body.slug());
    }
}

const VIEW: Viewport = Viewport {
    width: 360,
    height: 900,
    scale_percent: 100,
};

fn app() -> Element {
    let peeked = use_context::<Arc<AnyPeeked>>();
    rsx! {
        Ds {
            appearance: Appearance::default(),
            material: Material::Window,
            Card { peeked }
        }
    }
}

fn harness(peeked: Arc<AnyPeeked>) -> Harness {
    Harness::new(app, HarnessConfig::new(VIEW).with_context(peeked))
}

#[test]
fn the_pane_in_a_real_document_lists_the_file_and_its_facts() {
    // name, what was peeked, lines or rows drawn, facts listed
    let cases: Vec<(&str, Arc<AnyPeeked>, &str, usize, usize)> = vec![
        ("code", body("code"), ".anyview-line", 16, 5),
        ("plain", body("plain"), ".anyview-line", 40, 5),
        ("table", body("table"), ".ds-table-cell", 40 * 3, 6),
        ("archive", body("archive"), ".ds-table-cell", 3 * 2, 4),
        ("font", body("font"), ".anyview-specimen-line", 3, 6),
    ];
    for (name, peeked, selector, drawn, facts) in cases {
        let file = peeked.name.clone();
        let harness = harness(peeked);
        assert_eq!(
            harness.text_of(".anyview-pane-title").as_deref(),
            Some(file.as_str()),
            "{name}"
        );
        assert_eq!(harness.count(selector), drawn, "{name}");
        assert_eq!(harness.count(".ds-fact-list-item"), facts, "{name}");
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a laid-out pane rectangle in pixels is non-negative and small"
)]
#[test]
fn the_specimen_is_inked_in_a_real_document_with_the_panes_ink() {
    let mut harness = harness(body("font"));
    let shot = harness.render_over(Backdrop::Clear).unwrap();
    let rect = harness.rect(".anyview-specimen-line").unwrap();
    assert!(
        rect.size.width.0 > 100.0 && rect.size.height.0 > 20.0,
        "{rect:?}"
    );
    let (left, top) = (rect.origin.x.0 as u32, rect.origin.y.0 as u32);
    let (width, height) = (rect.size.width.0 as u32, rect.size.height.0 as u32);
    let ground = shot.get_pixel(left, top).0;
    let inked = (top..top + height)
        .flat_map(|y| (left..left + width).map(move |x| (x, y)))
        .filter(|(x, y)| shot.get_pixel(*x, *y).0 != ground)
        .count();
    // Capital letters cover a good part of their line's box.
    assert!(
        inked > (width * height) as usize / 20,
        "{inked} inked of {}",
        width * height
    );
}

/// The launcher's box for the pane: its column inside the UI kit's padding.
const HOST: Viewport = Viewport {
    width: 328,
    height: 318,
    scale_percent: 100,
};

fn hosted() -> Element {
    let peeked = use_context::<Arc<AnyPeeked>>();
    rsx! {
        Ds {
            appearance: Appearance::default(),
            material: Material::Window,
            div {
                id: "host",
                style: "position:relative;display:flex;flex-direction:column;width:328px;height:318px;overflow:hidden",
                Card { peeked }
            }
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the host is a few hundred pixels tall"
)]
#[test]
fn the_pane_fits_the_box_it_is_given_and_shows_its_name_and_every_fact() {
    let names = [
        "picture", "page", "plain", "code", "table", "tree", "markdown", "archive", "font", "facts",
    ];
    for name in names {
        let peeked = body(name);
        let config = HarnessConfig::new(Viewport {
            width: 360,
            height: 700,
            scale_percent: 100,
        })
        .with_context(peeked);
        let harness = Harness::new(hosted, config);
        let host = harness.rect("#host").unwrap();
        let inside = |selector: &str| {
            let rect = harness
                .rect(selector)
                .unwrap_or_else(|| panic!("{name}: no {selector}"));
            let bottom = rect.origin.y.0 + rect.size.height.0;
            let right = rect.origin.x.0 + rect.size.width.0;
            assert!(
                bottom <= host.origin.y.0 + host.size.height.0 + 0.5,
                "{name}: {selector} ends at {bottom}, the host at {}",
                host.origin.y.0 + host.size.height.0
            );
            assert!(
                right <= host.origin.x.0 + host.size.width.0 + 0.5,
                "{name}: {selector} reaches {right}"
            );
            rect
        };
        let pane = inside(".anyview-pane");
        assert!(
            (pane.size.height.0 - f32::from(HOST.height as u16)).abs() < 1.0,
            "{name}: the pane is {} tall in a {} tall box",
            pane.size.height.0,
            HOST.height
        );
        let media = inside(".anyview-pane-media");
        assert!(
            media.size.height.0 > 40.0,
            "{name}: the media box is {}",
            media.size.height.0
        );
        inside(".anyview-pane-title");
        // Every fact, not only the first, lies inside the host: the media box gave way to them.
        inside(".ds-fact-list");
    }
}

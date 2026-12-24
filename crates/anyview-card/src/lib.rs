//! Draws a page of [`anyview`]'s in a window: one component for every shape a page has, so a
//! program that shows this card shows every file `anyview` opens.
//!
//! The card reads no file. A program opens a [`View`](anyview::View) on a thread of its own, keeps
//! the page it gave, and hands it here with the facts in its own words.

mod grid;
mod lines;
mod picture;

use anyview::Page;
use dioxus::prelude::*;
use std::sync::Arc;
use ui_components::components::fields::fact_list::{Fact, FactList};
use ui_components::prelude::{AppStyle, Icon, IconSize, IconSource, IconView};
use ui_components::root::common::Common;
use ui_components::style::icon::family::PlateFamily;
use ui_components::style::icon::render::IconPx;

/// The card's stylesheet.
pub const STYLE: &str = include_str!("card.css");

/// The file called `name`: its page, or a glyph when it has none to draw, over its facts. It fills
/// the box it is in, with no space of its own around it, and takes no keys.
///
/// `page` is shared so that a program can keep it and hand it over on every render without copying
/// a picture.
#[component]
pub fn Card(
    name: String,
    #[props(default)] page: Option<Arc<Page>>,
    #[props(default)] facts: Vec<Fact>,
    #[props(default)] common: Common,
) -> Element {
    let data = common.data_attributes();
    rsx! {
        AppStyle { css: STYLE }
        div {
            id: common.id.clone(),
            class: common.class("anyview-pane"),
            role: "region",
            "aria-label": "{name} preview",
            "data-body": page.as_deref().map_or("none", shape),
            ..data,
            div { class: "anyview-pane-media", {drawn(page.as_ref(), &name)} }
            if !facts.is_empty() {
                div { class: "anyview-pane-facts", FactList { facts } }
            }
        }
    }
}

/// What a test or a stylesheet knows the shape of `page` by.
fn shape(page: &Page) -> &'static str {
    match page {
        Page::Image(_) => "picture",
        Page::Text(_) => "text",
        Page::Table(_) => "table",
        Page::Tree(_) => "tree",
        Page::List(_) => "list",
        _ => "none",
    }
}

fn drawn(page: Option<&Arc<Page>>, name: &str) -> Element {
    let Some(page) = page else {
        return glyph();
    };
    match &**page {
        Page::Image(_) => rsx! {
            picture::Picture { page: page.clone(), label: name.to_owned() }
        },
        Page::Text(text) => lines::lines(text),
        Page::Table(table) => grid::table(table, name),
        Page::Tree(tree) => grid::tree(tree, name),
        Page::List(list) => grid::list(list, name),
        // A shape this version does not know.
        _ => glyph(),
    }
}

/// What stands for a file with nothing to draw.
fn glyph() -> Element {
    rsx! {
        IconView {
            source: IconSource::Glyph(Icon::File),
            size: IconSize::Px(IconPx(64)),
            plate: Some(PlateFamily::Blue),
        }
    }
}

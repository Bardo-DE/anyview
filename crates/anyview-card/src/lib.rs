//! Draws a page of [`anyview`]'s in a window: one component for every shape a page has, so a
//! program that shows this card shows every file `anyview` opens.
//!
//! The card reads no file. A program opens a [`View`](anyview::View) on a thread of its own, keeps
//! the page it gave, and hands it here with the facts in its own words.

mod grid;
mod lines;
mod picture;
mod scroll;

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

/// What the card is for, which says how much of a text or a table it draws.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Form {
    /// A preview to read: text, a table, a tree and a list fill the height there is and scroll
    /// both ways, and the card says so when it does not show all of the file.
    #[default]
    Pane,
    /// A small picture of the file: its start, cut at the box, taking neither wheel nor keys.
    Thumbnail,
}

/// The most of a page that is drawn.
#[derive(Debug, Clone, Copy)]
struct Limits {
    lines: usize,
    /// Characters of one line.
    line_chars: usize,
    rows: usize,
    columns: usize,
}

impl Form {
    fn limits(self) -> Limits {
        match self {
            Form::Pane => Limits {
                lines: 2_000,
                line_chars: 2_000,
                rows: 500,
                columns: 26,
            },
            Form::Thumbnail => Limits {
                lines: 60,
                line_chars: 200,
                rows: 40,
                columns: 6,
            },
        }
    }
}

/// The file called `name`: its page, or a glyph when it has none to draw, over its facts. It fills
/// the box it is in, with no space of its own around it. As a [`Form::Pane`], a page of words or
/// cells takes the keyboard when it is clicked or tabbed to, for the keys that scroll it (arrows,
/// Page Up and Down, Home, End, Space); no other page takes any key.
///
/// `page` is shared so that a program can keep it and hand it over on every render without copying
/// a picture.
#[component]
pub fn Card(
    name: String,
    #[props(default)] page: Option<Arc<Page>>,
    #[props(default)] facts: Vec<Fact>,
    #[props(default)] form: Form,
    #[props(default)] common: Common,
) -> Element {
    let scrolls = form == Form::Pane
        && matches!(
            page.as_deref(),
            Some(Page::Text(_) | Page::Table(_) | Page::Tree(_) | Page::List(_))
        );
    let is_cut = scrolls && page.as_deref().is_some_and(|page| is_cut(page, form));
    let data = common.data_attributes();
    rsx! {
        AppStyle { css: STYLE }
        div {
            id: common.id.clone(),
            class: common.class("anyview-pane"),
            role: "region",
            "aria-label": "{name} preview",
            "data-body": page.as_deref().map_or("none", shape),
            "data-form": match form {
                Form::Pane => "pane",
                Form::Thumbnail => "thumbnail",
            },
            ..data,
            div {
                class: "anyview-pane-media",
                "data-scrolls": scrolls.then_some("yes"),
                if let (true, Some(page)) = (scrolls, page.as_ref()) {
                    // A list of one, so that another page starts at its top in a new box.
                    for page in [page] {
                        scroll::Scrolls {
                            key: "{Arc::as_ptr(page):p}",
                            label: "{name} contents",
                            {drawn(Some(page), &name, form)}
                        }
                    }
                } else {
                    {drawn(page.as_ref(), &name, form)}
                }
                if is_cut {
                    p { class: "anyview-cut", "Only part of this file is shown." }
                }
            }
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

/// Whether drawing `page` in `form` leaves some of its file out.
fn is_cut(page: &Page, form: Form) -> bool {
    let limits = form.limits();
    grid::cuts(page, form)
        || match page {
            Page::Text(text) => {
                !text.is_complete()
                    || text.as_str().lines().nth(limits.lines).is_some()
                    || text
                        .as_str()
                        .lines()
                        .any(|line| line.chars().nth(limits.line_chars).is_some())
            }
            Page::Table(table) => {
                !table.is_complete()
                    || table.rows().len() > limits.rows
                    || table.rows().iter().any(|row| row.len() > limits.columns)
            }
            Page::Tree(tree) => !tree.is_complete() || tree.nodes().len() > limits.rows,
            Page::List(list) => !list.is_complete() || list.entries().len() > limits.rows,
            Page::Image(_) => false,
            // A shape this version does not know is not drawn.
            _ => false,
        }
}

fn drawn(page: Option<&Arc<Page>>, name: &str, form: Form) -> Element {
    let Some(page) = page else {
        return glyph();
    };
    match &**page {
        Page::Image(_) => rsx! {
            picture::Picture { page: page.clone(), label: name.to_owned() }
        },
        Page::Text(text) => lines::lines(text, form.limits()),
        Page::Table(table) => grid::table(table, name, form),
        Page::Tree(tree) => grid::tree(tree, name, form),
        Page::List(list) => grid::list(list, name, form),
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

//! The first lines of a text.

use anyview::Text;
use dioxus::prelude::*;

/// The most lines that are drawn, and the most characters of one: past what a card has room for.
const LINES: usize = 60;
const LONG: usize = 200;

pub(crate) fn lines(text: &Text) -> Element {
    rsx! {
        pre { class: "anyview-lines", "data-face": "mono",
            for (at , line) in text.as_str().lines().take(LINES).enumerate() {
                div { key: "{at}", class: "anyview-line", {shown(line)} }
            }
        }
    }
}

/// An empty line keeps its height by a space that does not collapse.
fn shown(line: &str) -> &str {
    match line.char_indices().nth(LONG) {
        Some((end, _)) => &line[..end],
        None if line.is_empty() => "\u{a0}",
        None => line,
    }
}

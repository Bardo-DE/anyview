//! The first lines of a text.

use crate::Limits;
use anyview::Text;
use dioxus::prelude::*;

pub(crate) fn lines(text: &Text, limits: Limits) -> Element {
    rsx! {
        pre { class: "anyview-lines", "data-face": "mono",
            for (at , line) in text.as_str().lines().take(limits.lines).enumerate() {
                div { key: "{at}", class: "anyview-line", {shown(line, limits.line_chars)} }
            }
        }
    }
}

/// An empty line keeps its height by a space that does not collapse.
fn shown(line: &str, most: usize) -> &str {
    match line.char_indices().nth(most) {
        Some((end, _)) => &line[..end],
        None if line.is_empty() => "\u{a0}",
        None => line,
    }
}

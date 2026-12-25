//! The first lines of a text, its parts marked as the text says they are.

use crate::Limits;
use anyview::{Role, Span, Text};
use dioxus::prelude::*;

pub(crate) fn lines(text: &Text, limits: Limits) -> Element {
    rsx! {
        pre {
            class: "anyview-lines",
            "data-face": (!text.wraps()).then_some("mono"),
            "data-wraps": text.wraps().then_some("yes"),
            for (at , runs) in text.lines().take(limits.lines).enumerate() {
                div { key: "{at}", class: "anyview-line", {line(&runs, limits.line_chars)} }
            }
        }
    }
}

/// The runs of a line, up to `most` characters of them. An empty line keeps its height by a space
/// that does not collapse.
fn line(runs: &[(&str, Option<&Span>)], most: usize) -> Element {
    if runs.is_empty() {
        return rsx! { "\u{a0}" };
    }
    let mut left = most;
    let shown = runs.iter().map_while(|&(words, span)| {
        if left == 0 {
            return None;
        }
        match words.char_indices().nth(left) {
            Some((end, _)) => {
                left = 0;
                Some((&words[..end], span))
            }
            None => {
                left -= words.chars().count();
                Some((words, span))
            }
        }
    });
    rsx! {
        for (words , span) in shown {
            if let Some(span) = span {
                span {
                    "data-role": role(span.role()),
                    "data-strong": span.is_strong().then_some("yes"),
                    "data-emphasis": span.is_emphasis().then_some("yes"),
                    "data-struck": span.is_struck().then_some("yes"),
                    "data-link": span.link().is_some().then_some("yes"),
                    "{words}"
                }
            } else {
                "{words}"
            }
        }
    }
}

/// What the stylesheet knows a role by; nothing for plain words and one this version does not know.
fn role(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::Keyword => "keyword",
        Role::Operator => "operator",
        Role::String => "string",
        Role::Escape => "escape",
        Role::Comment => "comment",
        Role::Number => "number",
        Role::Constant => "constant",
        Role::Type => "type",
        Role::Function => "function",
        Role::Variable => "variable",
        Role::Punctuation => "punctuation",
        Role::Attribute => "attribute",
        Role::Tag => "tag",
        Role::Heading => "heading",
        Role::Code => "code",
        Role::Quote => "quote",
        Role::Marker => "marker",
        Role::Inserted => "inserted",
        Role::Deleted => "deleted",
        Role::Plain | _ => return None,
    })
}

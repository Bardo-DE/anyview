//! Markdown and source code: the words, and what is said of them.

use anyview::{Kind, Page, Role, Size, Text, View};
use std::io::Cursor;

fn text(name: &str, source: impl Into<Vec<u8>>) -> Text {
    let mut view = View::options()
        .name(name)
        .read(Cursor::new(source.into()))
        .expect("text");
    assert_eq!(view.kind(), Kind::Text);
    let Page::Text(text) = view.page(0, Size::new(100, 100)).expect("a page") else {
        panic!("not text");
    };
    text
}

/// The words of each span of `text` that is `role`.
fn marked(text: &Text, role: Role) -> Vec<&str> {
    text.spans()
        .iter()
        .filter(|span| span.role() == role)
        .map(|span| &text.as_str()[span.range()])
        .collect()
}

#[test]
fn markdown_is_shown_formatted_and_nothing_it_names_is_fetched() {
    let shown = text(
        "a.md",
        "# Title\n\nSome **bold** and [a link](https://example.org/x).\n\n- one\n- two\n\n\
         > quoted\n\n![a cat](http://example.org/cat.png)\n",
    );
    assert_eq!(
        shown.as_str(),
        "Title\n\nSome bold and a link.\n\n• one\n• two\n\n│ quoted\n\na cat"
    );
    assert!(shown.wraps() && shown.is_complete());
    assert_eq!(marked(&shown, Role::Heading), ["Title"]);
    let links: Vec<_> = shown
        .spans()
        .iter()
        .filter_map(|span| Some((&shown.as_str()[span.range()], span.link()?)))
        .collect();
    assert_eq!(
        links,
        [
            ("a link", "https://example.org/x"),
            ("a cat", "http://example.org/cat.png")
        ]
    );
    assert!(
        shown
            .spans()
            .iter()
            .any(|span| span.is_strong() && &shown.as_str()[span.range()] == "bold")
    );
    let rejoined: Vec<String> = shown
        .lines()
        .map(|runs| runs.iter().map(|(words, _)| *words).collect())
        .collect();
    assert_eq!(rejoined.join("\n"), shown.as_str());
}

#[test]
fn markdown_that_is_cut_deeply_nested_or_enormous_stays_small() {
    assert_eq!(text("a.md", "**never closed").as_str(), "**never closed");
    let nested = text("a.md", format!("{}x", "> ".repeat(10_000)));
    assert!(nested.as_str().len() < 100, "{}", nested.as_str().len());
    let long = text("a.md", "words *and* more\n\n".repeat(200_000));
    assert!(!long.is_complete());
    assert!(long.as_str().len() < 2 << 20);
}

#[cfg(feature = "code")]
#[test]
fn source_code_is_marked_by_its_first_line_or_its_name() {
    let rust = "fn main() {\n    let one = 1; // one\n}\n";
    let shown = text("a.rs", rust);
    assert_eq!(shown.as_str(), rust);
    assert!(!shown.wraps());
    assert!(marked(&shown, Role::Keyword).contains(&"fn"));
    assert_eq!(marked(&shown, Role::Number), ["1"]);
    assert!(!marked(&text("run", "#!/bin/sh\necho 'hi'\n"), Role::String).is_empty());
    assert!(text("notes.txt", rust).spans().is_empty());
    // A fenced block in Markdown is marked by its label.
    let fenced = text("a.md", "```rust\nfn x() {}\n```\n");
    assert_eq!(fenced.as_str(), "fn x() {}");
    assert!(marked(&fenced, Role::Keyword).contains(&"fn"));
}

#[cfg(feature = "code")]
#[test]
fn source_code_that_is_cut_or_enormous_is_all_still_there() {
    let cut = "let a = \"never closed";
    assert_eq!(text("a.rs", cut).as_str(), cut);
    let long = text("a.rs", "let a = 1;\n".repeat(200_000));
    assert!(!long.is_complete());
    assert!(long.as_str().len() > 1_000_000);
    assert!(
        long.spans()
            .iter()
            .all(|span| span.range().end <= 270 << 10)
    );
}

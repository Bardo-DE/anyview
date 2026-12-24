//! Data looked into as a program does it.

use anyview::{Kind, Page, Size, Tree, View};
use std::io::Cursor;

const FIT: Size = Size::new(100, 100);

fn open(text: &str, name: &str) -> View {
    View::options()
        .name(name)
        .read(Cursor::new(text.as_bytes().to_vec()))
        .expect("the example is well formed")
}

fn tree(view: &mut View) -> Tree {
    assert_eq!(view.kind(), Kind::Tree);
    let Page::Tree(tree) = view.page(0, FIT).expect("the page is read") else {
        panic!("not a tree");
    };
    tree
}

/// How deep each value is, its name, the value and how many are inside it.
fn plainly(tree: &Tree) -> Vec<(usize, Option<&str>, &str, Option<usize>)> {
    tree.nodes()
        .iter()
        .map(|node| (node.depth(), node.key(), node.value(), node.children()))
        .collect()
}

#[test]
fn values_come_before_those_inside_them() {
    let text = "\u{FEFF}{\"item\": \"br\\\"ead\", \"sizes\": [1, -2.5, null], \"none\": {}}";
    let read = tree(&mut open(text, "menu.json"));
    assert_eq!(
        plainly(&read),
        [
            (0, None, "{}", Some(3)),
            (1, Some("item"), "\"br\\\"ead\"", None),
            (1, Some("sizes"), "[]", Some(3)),
            (2, None, "1", None),
            (2, None, "-2.5", None),
            (2, None, "null", None),
            (1, Some("none"), "{}", Some(0)),
        ]
    );
    assert!(read.is_complete());
}

#[test]
fn one_value_after_another_are_all_at_the_top() {
    let read = tree(&mut open("{\"a\": 1}\n{\"a\": 2}\n", "log.jsonl"));
    let depths: Vec<_> = plainly(&read).iter().map(|node| node.0).collect();
    assert_eq!(depths, [0, 1, 0, 1]);
}

#[test]
fn of_many_the_first_are_given_and_all_are_counted() {
    let many = format!("[{}0]", "0,".repeat(9_999));
    let read = tree(&mut open(&many, "x.json"));
    assert_eq!(read.nodes()[0].children(), Some(10_000));
    assert_eq!((read.nodes().len(), read.is_complete()), (101, false));
    let lines = tree(&mut open(&"{\"a\": 1}\n".repeat(9_999), "x.jsonl"));
    assert_eq!((lines.nodes().len(), lines.is_complete()), (2_000, false));
    let long = tree(&mut open(&format!("\"{}\"", "語".repeat(9_999)), "x.json"));
    assert_eq!(long.nodes()[0].value().chars().count(), 203);
}

#[test]
fn what_does_not_read_as_data_is_text() {
    let deep = "[".repeat(100_000);
    for text in ["{\"a\": ", "bread, milk", "", &deep, "[1, 2] and more"] {
        assert_eq!(open(text, "x.json").kind(), Kind::Text, "{text:.20}");
    }
    assert_eq!(open("[1, 2]", "x.txt").kind(), Kind::Text);
}

#[test]
fn what_was_read_before_a_limit_stands() {
    let text = format!("{{\"a\": [{}0]}}", "0,".repeat(50_000));
    let mut view = View::options()
        .name("x.json")
        .max_bytes(20 << 10)
        .read(Cursor::new(text.into_bytes()))
        .unwrap();
    let read = tree(&mut view);
    assert!(!read.is_complete());
    let inside = read.nodes()[1].children().unwrap();
    assert!((9_000..=10_240).contains(&inside), "{inside}");
}

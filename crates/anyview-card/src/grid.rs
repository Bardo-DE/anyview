//! The first rows of a table, of a tree and of a list: in the kit's `Table` in a pane, and as
//! plain boxes that take nothing in a thumbnail.

use crate::Form;
use anyview::{Entry, List, Node, Page, Table, Tree};
use dioxus::prelude::*;
use ui_components::components::lists::table::model::{TableColumn, TableRow};
use ui_components::components::lists::table::view::Table as Grid;
use ui_components::prelude::Px;

/// The most characters of a cell that are drawn.
const LONG: usize = 100;

/// How wide each column starts.
const COLUMN: Px = Px(120.0);

/// The rows as they are, under the letters a spreadsheet gives its columns: whether the first row
/// is a header is not known.
pub(crate) fn table(table: &Table, name: &str, form: Form) -> Element {
    let limits = form.limits();
    let rows = || table.rows().iter().take(limits.rows);
    // No row is no column.
    let width = rows().map(Vec::len).max().unwrap_or(0).min(limits.columns);
    let titles = ('A'..='Z').take(width).map(String::from).collect();
    let cells = rows().map(|row| {
        (0..width)
            .map(|at| row.get(at).map_or_else(String::new, |cell| cut(cell)))
            .collect()
    });
    grid(form, name, titles, cells.collect())
}

/// Each value beside its name, set in by how deep it lies.
pub(crate) fn tree(tree: &Tree, name: &str, form: Form) -> Element {
    let row = |node: &Node| {
        let indent = "\u{2003}".repeat(node.depth().min(8));
        let key = node.key().map(cut).unwrap_or_default();
        vec![format!("{indent}{key}"), value(node)]
    };
    let rows = tree
        .nodes()
        .iter()
        .take(form.limits().rows)
        .map(row)
        .collect();
    grid(
        form,
        name,
        vec!["Name".to_owned(), "Value".to_owned()],
        rows,
    )
}

/// The value of `node`, or how many are inside it, in its own brackets.
fn value(node: &Node) -> String {
    counted(node).unwrap_or_else(|| cut(node.value()))
}

/// How many are inside `node`, in its own brackets, if it holds others.
fn counted(node: &Node) -> Option<String> {
    let count = node.children()?;
    let (open, close) = node.value().split_at_checked(1)?;
    Some(format!("{open}{count}{close}"))
}

pub(crate) fn list(list: &List, name: &str, form: Form) -> Element {
    let row = |entry: &Entry| {
        let name = entry.name().trim_end_matches('/');
        if entry.is_dir() {
            vec![format!("{}/", cut(name)), String::new()]
        } else {
            let size = entry.size().map(size).unwrap_or_default();
            vec![cut(name), size]
        }
    };
    let rows = list
        .entries()
        .iter()
        .take(form.limits().rows)
        .map(row)
        .collect();
    grid(form, name, vec!["Name".to_owned(), "Size".to_owned()], rows)
}

/// Whether a text that `form` draws of `page`'s rows is cut at `LONG` characters.
pub(crate) fn cuts(page: &Page, form: Form) -> bool {
    let limits = form.limits();
    let long = |text: &str| text.chars().nth(LONG).is_some();
    match page {
        Page::Table(table) => table
            .rows()
            .iter()
            .take(limits.rows)
            .any(|row| row.iter().take(limits.columns).any(|cell| long(cell))),
        Page::Tree(tree) => tree.nodes().iter().take(limits.rows).any(|node| {
            node.key().is_some_and(long) || (counted(node).is_none() && long(node.value()))
        }),
        Page::List(list) => list
            .entries()
            .iter()
            .take(limits.rows)
            .any(|entry| long(entry.name().trim_end_matches('/'))),
        Page::Image(_) | Page::Text(_) => false,
        // A shape this version does not know is not drawn.
        _ => false,
    }
}

fn cut(text: &str) -> String {
    text.chars().take(LONG).collect()
}

/// `bytes` in the largest unit there is one of, counted in thousands.
fn size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["kB", "MB", "GB", "TB"];
    if bytes < 1_000 {
        return format!("{bytes} B");
    }
    let mut tenths = bytes / 100;
    let mut unit = 0;
    while tenths >= 10_000 && unit + 1 < UNITS.len() {
        tenths /= 1_000;
        unit += 1;
    }
    format!("{}.{} {}", tenths / 10, tenths % 10, UNITS[unit])
}

/// `rows` under `titles`, to look at only: nothing sorts and nothing is chosen.
fn grid(form: Form, label: &str, titles: Vec<String>, rows: Vec<Vec<String>>) -> Element {
    // The columns' own width, so that a box narrower than they are scrolls to the rest.
    let width = titles.len() * COLUMN.0 as usize;
    if form == Form::Thumbnail {
        return still(label, width, titles, rows);
    }
    let columns: Vec<TableColumn<usize>> = titles
        .into_iter()
        .enumerate()
        .map(|(at, title)| TableColumn::new(at, title, COLUMN).sortable(false))
        .collect();
    let rows: Vec<TableRow<usize>> = rows
        .into_iter()
        .enumerate()
        .map(|(at, row)| {
            let label = row.first().cloned().unwrap_or_default();
            let cells = row.iter().map(|cell| rsx! { "{cell}" }).collect();
            TableRow::new(at, label, cells)
        })
        .collect();
    rsx! {
        div { class: "anyview-grid", style: "width:{width}px",
            Grid::<usize, usize> {
                label: label.to_owned(),
                columns,
                rows,
                on_sort: move |_| {},
                onselect: move |_| {},
            }
        }
    }
}

/// The same rows as plain boxes: a thumbnail lies in another program's window, and the kit's
/// list would take that window's Tab, arrows and clicks.
fn still(label: &str, width: usize, titles: Vec<String>, rows: Vec<Vec<String>>) -> Element {
    rsx! {
        div {
            class: "anyview-grid",
            style: "width:{width}px",
            role: "table",
            "aria-label": "{label}",
            for (at, row) in std::iter::once(titles).chain(rows).enumerate() {
                div {
                    key: "{at}",
                    class: "anyview-still-row",
                    role: "row",
                    "data-head": (at == 0).then_some("yes"),
                    for cell in row {
                        span { class: "anyview-still-cell", role: "cell", style: "width:{COLUMN.0}px", "{cell}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::size;

    #[test]
    fn a_size_is_in_the_unit_a_person_would_use() {
        for (bytes, text) in [
            (999, "999 B"),
            (1_000, "1.0 kB"),
            (999_999, "999.9 kB"),
            (1_550_000, "1.5 MB"),
            (u64::MAX, "18446744.0 TB"),
        ] {
            assert_eq!(size(bytes), text);
        }
    }
}

//! The first rows of a table, of a tree and of a list, all in the kit's `Table`.

use crate::Limits;
use anyview::{Entry, List, Node, Table, Tree};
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
pub(crate) fn table(table: &Table, name: &str, limits: Limits) -> Element {
    let rows = || table.rows().iter().take(limits.rows);
    // No row is no column.
    let width = rows().map(Vec::len).max().unwrap_or(0).min(limits.columns);
    let titles = ('A'..='Z').take(width).map(String::from).collect();
    let cells = rows().map(|row| {
        (0..width)
            .map(|at| row.get(at).map_or_else(String::new, |cell| cut(cell)))
            .collect()
    });
    grid(name, titles, cells.collect())
}

/// Each value beside its name, set in by how deep it lies.
pub(crate) fn tree(tree: &Tree, name: &str, limits: Limits) -> Element {
    let row = |node: &Node| {
        let indent = "\u{2003}".repeat(node.depth().min(8));
        let key = node.key().map(cut).unwrap_or_default();
        vec![format!("{indent}{key}"), value(node)]
    };
    let rows = tree.nodes().iter().take(limits.rows).map(row).collect();
    grid(name, vec!["Name".to_owned(), "Value".to_owned()], rows)
}

/// The value of `node`, or how many are inside it, in its own brackets.
fn value(node: &Node) -> String {
    match (node.children(), node.value().split_at_checked(1)) {
        (Some(count), Some((open, close))) => format!("{open}{count}{close}"),
        _ => cut(node.value()),
    }
}

pub(crate) fn list(list: &List, name: &str, limits: Limits) -> Element {
    let row = |entry: &Entry| {
        let name = entry.name().trim_end_matches('/');
        if entry.is_dir() {
            vec![format!("{}/", cut(name)), String::new()]
        } else {
            let size = entry.size().map(size).unwrap_or_default();
            vec![cut(name), size]
        }
    };
    let rows = list.entries().iter().take(limits.rows).map(row).collect();
    grid(name, vec!["Name".to_owned(), "Size".to_owned()], rows)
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
fn grid(label: &str, titles: Vec<String>, rows: Vec<Vec<String>>) -> Element {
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
    // The columns' own width, so that a box narrower than they are scrolls to the rest.
    let width = columns.len() * COLUMN.0 as usize;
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

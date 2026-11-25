//! Bringing the current hit of a find into view across the held rows and the scrolling ones.

use super::content::{CURRENT_HELD_HIT, CURRENT_HIT, HELD, LOOKS, ROOM, TABLE_ID};
use std::rc::Rc;
use ui_blitz::{ElementId, ScrollAnimate, ScrollAxis, ScrollCmd, ScrollHandle};
use ui_components::components::lists::virtual_table::columns_id;
use ui_components::host::document::DocumentHost;
use ui_components::host::found::Found;
use ui_components::host::measure::client_rect;
use ui_components::host::reveal::{ScrollSpan, nearest_scroll};
use ui_components::style::busy::wait_out_busy;

/// Scroll the table sideways the least that shows the cell of the current hit, clear of the
/// columns that are held in place. The toolkit's scroller moves the rows up and down; the columns wider
/// than the room are the table's own box, which is moved by a command. A hit in a held column
/// needs no scroll. Call it from a task.
pub(super) async fn show_across(host: Rc<dyn DocumentHost>, scroll: ScrollHandle) {
    let columns = columns_id(TABLE_ID);
    for attempt in 0..LOOKS {
        wait_out_busy(attempt).await;
        match host.geometry().find(CURRENT_HELD_HIT) {
            Found::Element(_) => return,
            Found::Busy => continue,
            Found::Missing | Found::BadSelector | Found::Unreachable => {}
        }
        let (Found::Element(table), Found::Element(held), Found::Element(cell)) = (
            host.geometry().find(ROOM),
            host.geometry().find(HELD),
            host.geometry().find(CURRENT_HIT),
        ) else {
            continue;
        };
        let (Some(table), Some(held), Some(cell)) = (
            client_rect(&table).await,
            client_rect(&held).await,
            client_rect(&cell).await,
        ) else {
            continue;
        };
        if cell.size.width.0 <= 0.0 {
            continue;
        }
        // All three rects are the window's. The room is the columns that scroll: from where the
        // held columns end to the table's right edge. The scrolling box's own rect is not used,
        // since Blitz moves a scrolled box's rect by its own scroll.
        let start = held.origin.x.0 + held.size.width.0;
        let span = ScrollSpan {
            start: cell.origin.x.0 - start,
            length: cell.size.width.0,
        };
        let by = nearest_scroll(0.0, table.origin.x.0 + table.size.width.0 - start, span);
        if by != 0.0 {
            scroll.send(ScrollCmd::By {
                element: ElementId::new(&columns),
                axis: ScrollAxis::X,
                delta: f64::from(by),
                animate: ScrollAnimate::Instant,
            });
        }
        return;
    }
}

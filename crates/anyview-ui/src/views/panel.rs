//! The sidebar: the body of a pane of the window's split view, never the toolkit's `SidePanel`. The toolkit's
//! `Sidebar` with the file's views as the rows of its first section (Thumbnails, Contents, Info,
//! as Preview's sidebar lists them), and under them, once it is open, the chosen view in the
//! sidebar's fill section: the open file's card or the family's own list, taking the room the rows
//! leave. Whether the pane is open and what it is on is the panel machine's; how wide it is, is the
//! split view's.

use crate::families::InfoCard;
use crate::{PanelTab, PanelTabs};
use anyview_core::{Facts, FormatKind};
use base_words::Word;
use dioxus::prelude::*;
use ui_components::components::chrome::sidebar::Sidebar;
use ui_components::components::chrome::sidebar_model::{SidebarFill, SidebarSection};
use ui_components::prelude::{Common, Icon, ListItem, Row, RowLeading};
use ui_components::root::pass_through::ExtraClass;
use ui_components::style::tokens::control_size::SidebarSize;
use ui_core::vocab::RowState;

/// How wide the sidebar opens, in logical pixels, as mailo's and temor's do: a window that opens
/// with it shown is this much wider than its content, so the sidebar does not squeeze it (Preview
/// widens its window by the sidebar).
pub(super) const WIDTH: u32 = 232;

/// The icon of a view's row.
fn icon_of(tab: PanelTab) -> Icon {
    match tab {
        PanelTab::Thumbnails => Icon::Grid,
        PanelTab::Contents => Icon::ListTree,
        PanelTab::Sheets => Icon::Table,
        PanelTab::Info => Icon::Info,
        PanelTab::Tracks => Icon::Music,
    }
}

/// The sidebar: `tab` is the view it is on, `tabs` those the file has, and `name`, `kind` and
/// `facts` the file the Info view is the card of. `body` is the family's list for the other views, and `header` the gap that clears the titlebar.
#[component]
pub(super) fn InfoPanel(
    tab: PanelTab,
    tabs: PanelTabs,
    name: String,
    kind: Option<FormatKind>,
    facts: Facts,
    body: Option<Element>,
    header: Option<Element>,
    shown: bool,
    onchoose: EventHandler<PanelTab>,
) -> Element {
    let rows: Vec<ListItem<PanelTab>> = PanelTab::ALL
        .iter()
        .copied()
        .filter(|candidate| tabs.contains(*candidate))
        .map(|view| {
            let selection = view == tab;
            ListItem::row(
                view,
                view.label(),
                rsx! {
                    Row {
                        title: view.label(),
                        leading: RowLeading::Icon(icon_of(view)),
                        state: RowState {
                            selection,
                            ..RowState::default()
                        },
                        onclick: move |_| onchoose.call(view),
                    }
                },
            )
        })
        .collect();
    let mut sections = vec![SidebarSection::List(rows)];
    // Folded away, the sidebar that peeks is the views alone: what is under them is drawn only
    // once the sidebar is open.
    if shown {
        sections.push(SidebarSection::Fill(rsx! {
            div { class: "viewer-panel-view",
                match tab {
                    PanelTab::Info => rsx! {
                        InfoCard { name, kind, facts }
                    },
                    PanelTab::Thumbnails | PanelTab::Contents | PanelTab::Sheets | PanelTab::Tracks => {
                        rsx! {}
                    }
                }
                if let Some(body) = body {
                    {body}
                }
            }
        }));
    }
    rsx! {
        div { class: "viewer-panel",
            Sidebar::<PanelTab> {
                label: "Sidebar",
                // The ladder's 32, mailo's and temor's.
                size: SidebarSize::Medium,
                fill: SidebarFill::Flat,
                sections,
                cursor: Some(tab),
                header,
                onselect: move |picked: PanelTab| onchoose.call(picked),
                // A right click here is the sidebar's, not the file's menu.
                oncontextmenu: EventHandler::new(|_: MouseEvent| {}),
                common: Common {
                    extra_class: ExtraClass::parse("viewer-panel-side").ok(),
                    ..Common::default()
                },
            }
        }
    }
}

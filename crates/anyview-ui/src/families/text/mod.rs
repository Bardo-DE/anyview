//! Text, code, Markdown, tables and JSON: the text stage's view. A file is opened once on a
//! worker (`doc`); the lines on screen are a window a worker read and highlighted, and a
//! Markdown file's page is a sealed frame (`frame`).

mod doc;
mod edit;
mod find;
mod frame;
mod modes;
mod tabs;
mod view;
mod wrap;

pub(crate) use doc::found_in;
pub use doc::{LineWindow, TextDoc};
pub use find::FoundHits;
pub(crate) use find::top_for;
pub(crate) use find::{Mark, Snippet, clip, cut};

use crate::families::view::{Area, Held, HitLine, StageCx, StageView};
use crate::io::{Job, OpenError, OpenPort};
use crate::{
    Command, Editable, FileAccess, HitIndex, LineTotal, LoadFlow, PageLines, PanelTab, PanelTabs,
    Stage, StageCommand, StageFamily, StageIn, StageParams, TextExtent, TextIn, TextParams,
    TextStage, TextView, TextViews, Ticket, TypedText,
};
use anyview_core::work::Stop;
use anyview_core::{Facts, FindOptions, FormatKind, LineIndex, Resume, Sniffed, Source};
use dioxus::prelude::*;
use std::sync::Arc;
use ui_components::components::chrome::capsule::model::CapsuleSlot;
use ui_components::components::chrome::capsule::priority::{RankedSlot, essentials};
use ui_components::prelude::Icon;

/// The views a file of `kind` has: Markdown has its page and its source, everything else its
/// source only.
pub(crate) fn views_of(kind: FormatKind) -> TextViews {
    if kind == FormatKind::Markdown {
        TextViews::RenderedAndSource
    } else {
        TextViews::SourceOnly
    }
}

/// Plain text, source code, Markdown, delimited tables and JSON, shown as text.
#[derive(Debug, Clone, Copy)]
pub struct TextStageView;

impl StageView for TextStageView {
    const FAMILY: StageFamily = StageFamily::Text;
    const FLOW: LoadFlow = LoadFlow::PeekThenOpen;
    type Doc = TextDoc;

    fn first_frame(
        _ticket: Ticket,
        src: &Source,
        sniffed: &Sniffed,
        link: &OpenPort,
        stop: &Stop,
    ) -> Result<Option<TextDoc>, OpenError> {
        doc::first_frame(src, sniffed, link, stop)
    }

    fn open(
        _ticket: Ticket,
        src: &Source,
        sniffed: &Sniffed,
        link: &OpenPort,
        stop: &Stop,
    ) -> Result<TextDoc, OpenError> {
        doc::open(src, sniffed, link, stop)
    }

    fn facts(doc: &TextDoc) -> Facts {
        doc.facts.clone()
    }

    fn tabs(_doc: &TextDoc) -> PanelTabs {
        PanelTabs::of(&[PanelTab::Info])
    }

    fn params(doc: &TextDoc, _stage: &Stage, _area: Option<Area>) -> StageParams {
        let views = match doc.rendered {
            Some(_) => TextViews::RenderedAndSource,
            None => TextViews::SourceOnly,
        };
        StageParams::default().with_text(TextParams {
            views,
            extent: TextExtent {
                lines: LineTotal(doc.line_count()),
                page: PageLines(0),
            },
            editable: doc.editable(),
            ..TextParams::default()
        })
    }

    fn params_seen(
        doc: &TextDoc,
        stage: &Stage,
        area: Option<Area>,
        lines: Option<&LineWindow>,
    ) -> StageParams {
        let params = Self::params(doc, stage, area);
        let (Stage::Text(text), Some(area)) = (stage, area) else {
            return params;
        };
        let place = view::place_of_text(text);
        let rows = view::rows_of(area.size.height.0, place.scale);
        let from = lines.map_or(&[][..], |window| window.from(place.line));
        let page = wrap::lines_per_page(from, rows, area.size.width.0, place.wrap, place.scale);
        let text = TextParams {
            extent: TextExtent {
                page: PageLines(page),
                ..params.text.extent
            },
            ..params.text
        };
        params.with_text(text)
    }

    fn arrived(_doc: &TextDoc, stage: &Stage, _left_at: &Resume) -> Vec<StageIn> {
        match stage {
            Stage::Text(TextStage::Finding { query, .. }) => {
                vec![StageIn::Text(TextIn::Find(query.clone()))]
            }
            Stage::NoStage
            | Stage::Raster(_)
            | Stage::Pdf(_)
            | Stage::Media(_)
            | Stage::Table(_)
            | Stage::Tree(_)
            | Stage::Text(TextStage::Reading { .. } | TextStage::Editing { .. }) => Vec::new(),
        }
    }

    fn stage(doc: &Arc<TextDoc>, cx: &StageCx) -> Element {
        rsx! { view::TextContent { doc: Held(Arc::clone(doc)), cx: cx.clone() } }
    }

    fn slots(doc: &TextDoc, cx: &StageCx) -> Vec<RankedSlot<Command>> {
        let mut buttons = vec![CapsuleSlot::button(
            Command::Stage(StageCommand::ToggleWrap),
            "Wrap Lines",
            Icon::Columns,
        )];
        // Done ends the editing; Edit starts it, for a file that is small enough and takes a save.
        match (cx.stage.edited(), doc.editable(), cx.access) {
            (Some(_), _, _) => buttons.push(CapsuleSlot::button(
                Command::Stage(StageCommand::Done),
                "Done",
                Icon::Check,
            )),
            (None, Editable::Yes, FileAccess::Writable) => buttons.push(CapsuleSlot::button(
                Command::Stage(StageCommand::Edit),
                "Edit",
                Icon::Pen,
            )),
            (None, Editable::Yes, FileAccess::ReadOnly) | (None, Editable::No, _) => {}
        }
        let mut slots = essentials(buttons);
        slots.extend(crate::families::found::standing(&cx.stage));
        slots
    }

    fn panel(_doc: &Arc<TextDoc>, _tab: PanelTab, _cx: &StageCx) -> Option<Element> {
        None
    }

    fn modes(doc: &Arc<TextDoc>, cx: &StageCx) -> Option<Element> {
        // Only a file with a page to preview has two views to choose between, and the text being
        // edited is its source.
        doc.rendered.as_ref()?;
        if cx.stage.edited().is_some() {
            return None;
        }
        let view = view::place_of(&cx.stage)?.view;
        let run = cx.run;
        Some(rsx! {
            modes::ViewModes {
                view,
                onpick: move |_| run.call(Command::Stage(StageCommand::ToggleSource)),
            }
        })
    }

    fn hit_lines(_doc: &Arc<TextDoc>, cx: &StageCx, upto: u32) -> Vec<HitLine> {
        let Some(found) = cx.hits.as_ref() else {
            return Vec::new();
        };
        (0..upto.min(found.0.count().0))
            .map(|index| {
                let snippet = found
                    .0
                    .snippet(HitIndex(index))
                    .cloned()
                    .unwrap_or_default();
                // A hit in a rendered page has no line to name.
                let place = found
                    .0
                    .get(HitIndex(index))
                    .map(|hit| find::hit_place(&found.0, hit, &snippet))
                    .unwrap_or_default();
                HitLine {
                    context: snippet.text,
                    matched: snippet.matched,
                    place,
                }
            })
            .collect()
    }

    fn edit_read(doc: &Arc<TextDoc>, ticket: Ticket) -> Option<Job> {
        Some(Job::EditRead {
            ticket,
            doc: Arc::clone(doc),
        })
    }

    fn search(
        doc: &Arc<TextDoc>,
        stage: &Stage,
        ticket: Ticket,
        query: &TypedText,
        options: FindOptions,
    ) -> Option<Job> {
        // What is searched is what is on screen: the page of a Markdown file, or its lines.
        let view = view::place_of(stage).map_or(TextView::Source, |place| place.view);
        Some(Job::Search {
            ticket,
            doc: Arc::clone(doc),
            query: query.clone(),
            options,
            view,
        })
    }

    fn lines(doc: &Arc<TextDoc>, ticket: Ticket, first: LineIndex, rows: u32) -> Option<Job> {
        Some(Job::Lines {
            ticket,
            doc: Arc::clone(doc),
            first,
            rows,
        })
    }
}

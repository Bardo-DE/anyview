//! Video and audio: the media stage's view. The player is the binary's (`io::media`); the window
//! holds a line to it, sends it the stage machine's commands and shows what it reports. A video
//! is a `TextureLayer` of the picture the player draws; an audio file is its cover, or a music
//! symbol over its title.

mod capsule;
mod doc;
mod live;
mod panel;
mod shelf;
mod trim;
mod view;
mod window;

pub(crate) use capsule::{bar_time, level_to_volume};
pub use doc::MediaDoc;
pub(crate) use live::tabs_offered;
pub use live::{MediaLive, MediaPlace, TrimMarks};
pub use shelf::{MediaShelf, use_media_shelf};
pub use window::audio_window_size;

use crate::families::view::{Area, Held, Leaving, StageCx, StageView};
use crate::io::{MediaLine, NaturalSize, OpenError, OpenPort};
use crate::{
    Command, MediaIn, MediaOffer, PanelTab, PanelTabs, Stage, StageFamily, StageIn, StageParams,
    Ticket,
};
use anyview_core::work::Stop;
use anyview_core::{Facts, FormatKind, Resume, Sniffed, Source};
use dioxus::prelude::*;
use std::sync::Arc;
use ui_components::components::chrome::capsule::priority::RankedSlot;

/// Video and audio.
#[derive(Debug, Clone, Copy)]
pub struct MediaStageView;

impl StageView for MediaStageView {
    const FAMILY: StageFamily = StageFamily::Media;
    /// A player keeps playing while its document lives, so the file left behind is not held.
    const LEAVING: Leaving = Leaving::Release;
    type Doc = MediaDoc;

    fn open(
        ticket: Ticket,
        src: &Source,
        sniffed: &Sniffed,
        link: &OpenPort,
        _stop: &Stop,
    ) -> Result<MediaDoc, OpenError> {
        doc::open(ticket, src, sniffed, link)
    }

    fn facts(doc: &MediaDoc) -> Facts {
        doc.facts.clone()
    }

    fn tabs(doc: &MediaDoc) -> PanelTabs {
        match doc.needs() {
            Some(_) => PanelTabs::of(&[PanelTab::Info]),
            None => PanelTabs::of(&[PanelTab::Info, PanelTab::Tracks, PanelTab::Contents]),
        }
    }

    fn natural(doc: &MediaDoc) -> Option<NaturalSize> {
        // A video is sized from its header before it opens; only a played audio file is sized here.
        let plays = doc.line().is_some();
        (doc.kind == FormatKind::Audio && plays).then(|| NaturalSize::Compact(audio_window_size()))
    }

    fn params(_doc: &MediaDoc, _stage: &Stage, _area: Option<Area>) -> StageParams {
        StageParams::default()
    }

    fn arrived(_doc: &MediaDoc, stage: &Stage, left_at: &Resume) -> Vec<StageIn> {
        match (stage, left_at) {
            (
                Stage::Media(_),
                Resume::Media {
                    at,
                    volume,
                    audio,
                    subtitles,
                },
            ) => vec![StageIn::Media(MediaIn::Restore {
                at: *at,
                volume: *volume,
                audio: *audio,
                subtitles: *subtitles,
            })],
            (
                Stage::NoStage
                | Stage::Raster(_)
                | Stage::Pdf(_)
                | Stage::Media(_)
                | Stage::Text(_)
                | Stage::Table(_)
                | Stage::Tree(_),
                Resume::Raster { .. }
                | Resume::Pdf { .. }
                | Resume::Media { .. }
                | Resume::Book { .. }
                | Resume::Text { .. }
                | Resume::Nothing,
            ) => Vec::new(),
        }
    }

    fn stage(doc: &Arc<MediaDoc>, cx: &StageCx) -> Element {
        rsx! { view::MediaContent { doc: Held(Arc::clone(doc)), cx: cx.clone() } }
    }

    fn slots(doc: &MediaDoc, cx: &StageCx) -> Vec<RankedSlot<Command>> {
        capsule::slots(doc, cx)
    }

    fn panel(doc: &Arc<MediaDoc>, tab: PanelTab, cx: &StageCx) -> Option<Element> {
        panel::body(doc, tab, cx)
    }

    fn line(doc: &MediaDoc) -> Option<Arc<dyn MediaLine>> {
        doc.line().map(Arc::clone)
    }

    fn lacks(doc: &MediaDoc) -> Option<anyview_core::Helper> {
        doc.needs().and_then(|needs| needs.helper)
    }

    fn media_offer(doc: &MediaDoc) -> MediaOffer {
        doc.offer().clone()
    }
}

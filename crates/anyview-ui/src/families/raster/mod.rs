//! Images: the raster stage's view. A picture is decoded and uploaded on a worker (`doc`),
//! placed by pure arithmetic over the stage machine's state (`geometry`), and drawn by a
//! `TextureLayer` that shows the visible texels (`view`).

mod crop;
mod doc;
mod geometry;
mod view;

pub use doc::{RasterBackend, RasterDoc, RasterDone, RasterJob, RasterOpen};
pub(crate) use view::PointerModes;

use crate::families::view::{Area, Held, StageCx, StageView};
use crate::io::{NaturalSize, OpenError, OpenPort};
use crate::{
    Animation, Command, FrameCount, LoadFlow, PanelTab, PanelTabs, RasterIn, Stage, StageFamily,
    StageIn, StageParams, Ticket, Tool,
};
use anyview_core::work::Stop;
use anyview_core::{Adjust, Facts, Permille, PixelSize, Resume, Sniffed, Source};
use dioxus::prelude::*;
use std::sync::Arc;
use ui_components::components::chrome::capsule::model::CapsuleSlot;
use ui_components::components::chrome::capsule::priority::RankedSlot;
use ui_components::components::chrome::toolbar::model::ToolbarItem;
use ui_components::prelude::Icon;
use ui_core::vocab::Availability;

/// How soon each control goes when the capsule is too wide for the stage (the toolkit's capsule).
const RANK_ROTATE: u8 = 2;
const RANK_ZOOM: u8 = 1;

/// The stage's parameters for a picture the person has changed: the room it fits is the kept part
/// of `base`, turned, since that is what is shown. The timing and the rest are `timing`'s.
pub(crate) fn adjusted_raster(
    timing: crate::RasterParams,
    raster: &crate::RasterStage,
    base: PixelSize,
    adjust: Adjust,
    area: Area,
) -> crate::RasterParams {
    let kept = adjust.kept(base).size;
    let turn = geometry::turn_of(raster).then(adjust.turn);
    let fit = geometry::fit(kept, turn, area);
    timing
        .with_viewport(crate::Viewport {
            shown: geometry::scale_of(raster, fit),
            fit,
        })
        .with_centre(geometry::centre_of(raster, kept, turn))
}

/// Raster and vector images.
#[derive(Debug, Clone, Copy)]
pub struct RasterStageView;

impl StageView for RasterStageView {
    const FAMILY: StageFamily = StageFamily::Raster;
    const FLOW: LoadFlow = LoadFlow::PeekThenOpen;
    type Doc = RasterDoc;

    fn first_frame(
        _ticket: Ticket,
        src: &Source,
        sniffed: &Sniffed,
        link: &OpenPort,
        _stop: &Stop,
    ) -> Result<Option<RasterDoc>, OpenError> {
        doc::first_frame(src, sniffed, link)
    }

    fn open(
        ticket: Ticket,
        src: &Source,
        sniffed: &Sniffed,
        link: &OpenPort,
        _stop: &Stop,
    ) -> Result<RasterDoc, OpenError> {
        let target = RasterOpen {
            source: src.clone(),
            sniffed: sniffed.clone(),
            texture: link.texture.clone(),
            plugins: Arc::clone(&link.image_plugins),
        };
        let done = <RasterBackend as crate::io::Backend>::run(
            &target,
            &mut (),
            RasterJob::Decode { ticket },
            &crate::io::Stop::new(),
        );
        done.result
    }

    fn facts(doc: &RasterDoc) -> Facts {
        doc.facts.clone()
    }

    fn tabs(_doc: &RasterDoc) -> PanelTabs {
        PanelTabs::of(&[PanelTab::Info])
    }

    fn params(doc: &RasterDoc, stage: &Stage, area: Option<Area>) -> StageParams {
        let timing = crate::RasterParams::default()
            .with_delays(doc.delays())
            .with_runs(doc.runs);
        let (Stage::Raster(raster), Some(area)) = (stage, area) else {
            return StageParams::default().with_raster(timing);
        };
        let turn = geometry::turn_of(raster);
        let fit = geometry::fit(doc.size, turn, area);
        let shown = geometry::scale_of(raster, fit);
        StageParams::default().with_raster(
            timing
                .with_viewport(crate::Viewport { shown, fit })
                .with_centre(geometry::centre_of(raster, doc.size, turn)),
        )
    }

    fn natural(doc: &RasterDoc) -> Option<NaturalSize> {
        // With no picture to show (its plugin is missing) there is nothing to fit the window to.
        doc.needs.is_none().then_some(NaturalSize::Pixels(doc.size))
    }

    fn arrived(doc: &RasterDoc, stage: &Stage, _left_at: &Resume) -> Vec<StageIn> {
        let animation = match stage {
            Stage::Raster(raster) => geometry::animation_of(raster),
            Stage::NoStage
            | Stage::Pdf(_)
            | Stage::Media(_)
            | Stage::Text(_)
            | Stage::Table(_)
            | Stage::Tree(_) => return Vec::new(),
        };
        match (
            doc.plays(),
            animation,
            std::num::NonZeroU32::new(doc.frames),
        ) {
            (true, Animation::Still, Some(count)) => {
                vec![StageIn::Raster(RasterIn::Animated(FrameCount(count)))]
            }
            (
                true,
                Animation::Playing { .. } | Animation::Paused { .. } | Animation::Ended { .. },
                _,
            )
            | (true, Animation::Still, None)
            | (false, _, _) => Vec::new(),
        }
    }

    fn stage(doc: &Arc<RasterDoc>, cx: &StageCx) -> Element {
        rsx! { view::RasterContent { doc: Held(Arc::clone(doc)), cx: cx.clone() } }
    }

    fn edit_offer(doc: &RasterDoc) -> crate::EditOffer {
        doc.offer
    }

    fn lacks(doc: &RasterDoc) -> Option<anyview_core::Helper> {
        doc.lacking
    }

    fn slots(doc: &RasterDoc, cx: &StageCx) -> Vec<RankedSlot<Command>> {
        if doc.needs.is_some() {
            return Vec::new();
        }
        use crate::StageCommand::{ZoomIn, ZoomOut};
        use anyview_core::FileAction::{RotateLeft, RotateRight};
        let (percent, at_floor) = match (&cx.stage, cx.area) {
            (Stage::Raster(raster), Some(area)) => {
                let adjust = cx.picture.adjust();
                let turn = geometry::turn_of(raster).then(adjust.turn);
                let fit = geometry::fit(adjust.kept(doc.size).size, turn, area);
                let shown = geometry::scale_of(raster, fit);
                (shown, shown <= crate::Viewport { shown, fit }.floor())
            }
            _ => (Permille::WHOLE, false),
        };
        // Zoom Out greys out where a step out can go no further.
        let zoom_out =
            ToolbarItem::new(Command::Stage(ZoomOut), "Zoom Out", Icon::Minus).with(if at_floor {
                Availability::Disabled
            } else {
                Availability::Enabled
            });
        // Soonest to go first when the stage is narrow (the toolkit's capsule): the rotate buttons, then
        // the zoom. An animation's play button stays.
        let mut slots = vec![
            CapsuleSlot::Item(zoom_out).droppable(RANK_ZOOM),
            CapsuleSlot::Readout(format!("{}%", percent.0 / 10)).droppable(RANK_ZOOM),
            CapsuleSlot::button(Command::Stage(ZoomIn), "Zoom In", Icon::Plus).droppable(RANK_ZOOM),
        ];
        if doc.offer != crate::EditOffer::Withheld {
            slots.push(CapsuleSlot::Divider.essential());
            slots.push(
                CapsuleSlot::button(Command::File(RotateLeft), "Rotate Left", Icon::RotateLeft)
                    .droppable(RANK_ROTATE),
            );
            slots.push(
                CapsuleSlot::button(
                    Command::File(RotateRight),
                    "Rotate Right",
                    Icon::RotateRight,
                )
                .droppable(RANK_ROTATE),
            );
        }
        if let (true, Stage::Raster(raster)) = (doc.plays(), &cx.stage) {
            let (label, icon) = match geometry::animation_of(raster) {
                Animation::Playing { .. } => ("Pause", Icon::Pause),
                Animation::Still | Animation::Paused { .. } | Animation::Ended { .. } => {
                    ("Play", Icon::Play)
                }
            };
            slots.push(CapsuleSlot::Divider.essential());
            slots.push(
                CapsuleSlot::button(
                    Command::Stage(crate::StageCommand::TogglePlayback),
                    label,
                    icon,
                )
                .essential(),
            );
        }
        slots
    }

    fn panel(_doc: &Arc<RasterDoc>, _tab: PanelTab, _cx: &StageCx) -> Option<Element> {
        None
    }

    fn modes(doc: &Arc<RasterDoc>, cx: &StageCx) -> Option<Element> {
        if doc.needs.is_some() {
            return None;
        }
        let run = cx.run;
        // Crop is a tool only of a picture that can be saved with changes.
        let tools = if cx.picture.can_edit() {
            vec![Tool::Select, Tool::Pan, Tool::Crop]
        } else {
            vec![Tool::Select, Tool::Pan]
        };
        Some(rsx! {
            view::PointerModes {
                tool: cx.hand.tool,
                tools,
                onpick: move |tool| run.call(Command::UseTool(tool)),
            }
        })
    }
}

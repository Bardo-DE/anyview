use super::super::*;
use crate::stage::zoom::{Viewport, ZoomDir};
use anyview_core::{DocPoint, DocUnit, Permille, QuarterTurn, Resume, Zoom};
use base_machine::machine::Machine;
use base_machine::time::stamp::Stamp;

const fn pt(x: i32, y: i32) -> DocPoint {
    DocPoint {
        x: DocUnit(x),
        y: DocUnit(y),
    }
}
/// The view as drawn: scale shown, scale that fits, content point at the middle.
const fn view(shown: u32, fit: u32, centre: DocPoint) -> Scene {
    (shown, fit, centre)
}

/// The scale shown, the scale that fits and the centre, which `params` makes into what a step
/// reads.
type Scene = (u32, u32, DocPoint);

fn params((shown, fit, centre): Scene) -> RasterParams {
    RasterParams {
        viewport: Viewport {
            shown: Permille(shown),
            fit: Permille(fit),
        },
        centre,
        ..RasterParams::default()
    }
}
const fn scale(permille: u32) -> Zoom {
    Zoom::Scale(Permille(permille))
}
const fn fitted(turn: QuarterTurn) -> RasterStage {
    RasterStage::Fitted {
        turn,
        anim: Animation::Still,
    }
}
const fn zoomed(zoom: Zoom, centre: DocPoint) -> RasterStage {
    RasterStage::Zoomed {
        turn: QuarterTurn::None,
        zoom,
        centre,
        anim: Animation::Still,
    }
}
const fn panning(centre: DocPoint) -> RasterStage {
    RasterStage::Panning {
        turn: QuarterTurn::None,
        zoom: scale(1000),
        centre,
        anim: Animation::Still,
    }
}
const fn remember(zoom: Zoom, centre: DocPoint) -> RasterOut {
    RasterOut::Remember(Resume::Raster { zoom, centre })
}

const HALF: Scene = view(500, 500, pt(0, 0));
const ACTUAL: Scene = view(1000, 500, pt(3200, 0));

/// Name, what the view shows, state before, input, state after, outputs.
type Case = (
    &'static str,
    Scene,
    RasterStage,
    RasterIn,
    RasterStage,
    &'static [RasterOut],
);

const CASES: &[Case] = &[
    (
        "a zoom step in from fit about the centre",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::ZoomStep {
            dir: ZoomDir::In,
            at: pt(0, 0),
        },
        zoomed(scale(625), pt(0, 0)),
        &[remember(scale(625), pt(0, 0))],
    ),
    (
        "a zoom step in holds the point under the pointer",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::ZoomStep {
            dir: ZoomDir::In,
            at: pt(6400, 0),
        },
        zoomed(scale(625), pt(1280, 0)),
        &[remember(scale(625), pt(1280, 0))],
    ),
    (
        "a zoom step out above fit stays zoomed",
        ACTUAL,
        zoomed(Zoom::Actual, pt(3200, 0)),
        RasterIn::ZoomStep {
            dir: ZoomDir::Out,
            at: pt(3200, 0),
        },
        zoomed(scale(800), pt(3200, 0)),
        &[remember(scale(800), pt(3200, 0))],
    ),
    (
        "a zoom step out that reaches fit refits",
        view(600, 500, pt(0, 0)),
        zoomed(scale(600), pt(0, 0)),
        RasterIn::ZoomStep {
            dir: ZoomDir::Out,
            at: pt(0, 0),
        },
        fitted(QuarterTurn::None),
        &[remember(Zoom::Fit, pt(0, 0))],
    ),
    (
        "a zoom step out from fit goes on below it",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::ZoomStep {
            dir: ZoomDir::Out,
            at: pt(0, 0),
        },
        zoomed(scale(400), pt(0, 0)),
        &[remember(scale(400), pt(0, 0))],
    ),
    (
        "a zoom step out stops at a tenth of actual size",
        view(100, 500, pt(0, 0)),
        zoomed(scale(100), pt(0, 0)),
        RasterIn::ZoomStep {
            dir: ZoomDir::Out,
            at: pt(0, 0),
        },
        zoomed(scale(100), pt(0, 0)),
        &[remember(scale(100), pt(0, 0))],
    ),
    (
        "double click on a fitted image goes to 1:1 at the point",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::DoubleClick { at: pt(6400, 0) },
        zoomed(Zoom::Actual, pt(3200, 0)),
        &[remember(Zoom::Actual, pt(3200, 0))],
    ),
    (
        "double click on a zoomed image goes back to fit",
        ACTUAL,
        zoomed(Zoom::Actual, pt(3200, 0)),
        RasterIn::DoubleClick { at: pt(100, 100) },
        fitted(QuarterTurn::None),
        &[remember(Zoom::Fit, pt(0, 0))],
    ),
    (
        "setting fit refits",
        ACTUAL,
        zoomed(Zoom::Actual, pt(3200, 0)),
        RasterIn::SetZoom {
            zoom: Zoom::Fit,
            at: pt(0, 0),
        },
        fitted(QuarterTurn::None),
        &[remember(Zoom::Fit, pt(0, 0))],
    ),
    (
        "setting a scale past the limit clamps it",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::SetZoom {
            zoom: scale(100_000),
            at: pt(0, 0),
        },
        zoomed(Zoom::Scale(Zoom::MAX_SCALE), pt(0, 0)),
        &[remember(Zoom::Scale(Zoom::MAX_SCALE), pt(0, 0))],
    ),
    (
        "a drag starts on a zoomed image",
        ACTUAL,
        zoomed(scale(1000), pt(3200, 0)),
        RasterIn::PanStart,
        panning(pt(3200, 0)),
        &[],
    ),
    (
        "a drag on a fitted image has nothing to move",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::PanStart,
        fitted(QuarterTurn::None),
        &[],
    ),
    (
        "the content follows the pointer",
        ACTUAL,
        panning(pt(3200, 3200)),
        RasterIn::PanBy(pt(640, -320)),
        panning(pt(2560, 3520)),
        &[],
    ),
    (
        "the drag ends zoomed and remembers where",
        ACTUAL,
        panning(pt(2560, 3520)),
        RasterIn::PanEnd,
        zoomed(scale(1000), pt(2560, 3520)),
        &[remember(scale(1000), pt(2560, 3520))],
    ),
    (
        "a zoom step during a drag is ignored",
        ACTUAL,
        panning(pt(0, 0)),
        RasterIn::ZoomStep {
            dir: ZoomDir::In,
            at: pt(0, 0),
        },
        panning(pt(0, 0)),
        &[],
    ),
    (
        "restoring a stored scale zooms to it",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::Restore {
            zoom: scale(2000),
            centre: pt(640, 640),
        },
        zoomed(scale(2000), pt(640, 640)),
        &[],
    ),
    (
        "restoring a stored scale clamps it",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::Restore {
            zoom: scale(0),
            centre: pt(0, 0),
        },
        zoomed(Zoom::Scale(Zoom::MIN_SCALE), pt(0, 0)),
        &[],
    ),
    (
        "restoring fit stays fitted",
        HALF,
        fitted(QuarterTurn::None),
        RasterIn::Restore {
            zoom: Zoom::Fit,
            centre: pt(0, 0),
        },
        fitted(QuarterTurn::None),
        &[],
    ),
];

#[test]
fn every_row_of_the_table_steps_as_written() {
    for (name, scene, from, input, state, outs) in CASES {
        let (next, out) = from.step(*input, Stamp(0), &params(*scene), &());
        assert_eq!(next, *state, "{name}: state");
        assert_eq!(out.as_slice(), *outs, "{name}: outputs");
        assert_eq!(next.wake(), None, "{name}: a still image keeps no timer");
    }
}

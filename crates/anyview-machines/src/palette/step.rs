//! The palette's transitions: the toolkit's machine, and the scope on top of it. The machine knows rows,
//! a query and a highlight; what is anyview's is handled here before it is asked: opening as a
//! find, the Find row, "Show All" and the find options, which keep the palette open (the first
//! three change what it lists), and typing in a find, which lists its first hits again.

use super::model::{
    HitList, Palette, PaletteIn, PaletteIndex, PaletteOut, PaletteParams, PaletteScope,
};
use crate::command::{Command, StageCommand};
use base_machine::machine::Machine;
use base_machine::time::stamp::Stamp;
use ui_core::palette::model::{
    PaletteIn as Base, PaletteOut as BaseOut, PaletteParams as BaseParams,
};

/// The palette, its scope and what it wants done, after one input.
pub(crate) type ScopedStep = (Palette, PaletteScope, Vec<PaletteOut>);

/// `palette` and its `scope` after `input` over the rows in `params`. The scope is `Commands`
/// whenever the palette is closed.
pub(crate) fn step_with_scope(
    palette: Palette,
    scope: PaletteScope,
    input: PaletteIn,
    at: Stamp,
    params: &PaletteParams,
) -> ScopedStep {
    let (palette, scope, outs) = dispatch(palette, scope, input, at, params);
    let scope = match palette {
        Palette::Open { .. } => scope,
        Palette::Closed => PaletteScope::Commands,
    };
    (palette, scope, outs)
}

fn dispatch(
    palette: Palette,
    scope: PaletteScope,
    input: PaletteIn,
    at: Stamp,
    params: &PaletteParams,
) -> ScopedStep {
    match input {
        PaletteIn::Open => through(palette, scope, Base::Open, at, params),
        PaletteIn::OpenFind(text) => match palette {
            Palette::Closed => {
                let count = counted(params);
                let (opened, outs) = palette.step(Base::Open, at, &count, &());
                let (typed, _) = opened.step(Base::Typed(text), at, &count, &());
                (
                    typed,
                    PaletteScope::Find(HitList::Brief),
                    commands(outs, params),
                )
            }
            Palette::Open { .. } => to_find(palette, scope),
        },
        PaletteIn::ToFind => to_find(palette, scope),
        // New text is a new list: a find lists its first hits again.
        PaletteIn::Typed(text) => {
            let scope = match scope {
                PaletteScope::Commands => PaletteScope::Commands,
                PaletteScope::Find(_) => PaletteScope::Find(HitList::Brief),
            };
            through(palette, scope, Base::Typed(text), at, params)
        }
        PaletteIn::Move(movement) => through(palette, scope, Base::Move(movement), at, params),
        PaletteIn::Pick(row) => picked(palette, scope, Base::Pick(row), Some(row), at, params),
        PaletteIn::Enter => {
            let row = match &palette {
                Palette::Open { selection, .. } => Some(*selection),
                Palette::Closed => None,
            };
            picked(palette, scope, Base::Enter, row, at, params)
        }
        PaletteIn::Close => through(palette, scope, Base::Close, at, params),
        PaletteIn::Elapsed => through(palette, scope, Base::Elapsed, at, params),
    }
}

/// The input as the toolkit's machine takes it, the scope as it is.
fn through(
    palette: Palette,
    scope: PaletteScope,
    input: Base,
    at: Stamp,
    params: &PaletteParams,
) -> ScopedStep {
    let (palette, outs) = palette.step(input, at, &counted(params), &());
    (palette, scope, commands(outs, params))
}

/// The machine's params: how many rows there are.
fn counted(params: &PaletteParams) -> BaseParams {
    BaseParams {
        rows: params.rows.len(),
    }
}

/// The machine's outputs with each run row named by the command it stands for.
fn commands(outs: Vec<BaseOut>, params: &PaletteParams) -> Vec<PaletteOut> {
    outs.into_iter()
        .filter_map(|out| match out {
            BaseOut::Opened => Some(PaletteOut::Opened),
            BaseOut::Closed => Some(PaletteOut::Closed),
            BaseOut::Run(row) => params.rows.get(row.0).cloned().map(PaletteOut::Run),
        })
        .collect()
}

/// What is typed becomes a find, listing its first hits from the top; a find stays as it is.
fn to_find(palette: Palette, scope: PaletteScope) -> ScopedStep {
    let query = match &palette {
        Palette::Open { query, .. } => query.clone(),
        Palette::Closed => return (palette, scope, vec![]),
    };
    match scope {
        PaletteScope::Commands => (
            Palette::open(query, PaletteIndex(0)),
            PaletteScope::Find(HitList::Brief),
            vec![],
        ),
        PaletteScope::Find(_) => (palette, scope, vec![]),
    }
}

/// `row` chosen with `input`. Three rows keep the palette open: "Show All", which lists every hit,
/// "Find", which makes the text a find, and a find option, which is run and leaves the palette as
/// it is (the viewer switches the option and searches again). Any other is the machine's: it runs and closes, and
/// a row that is not there is nothing.
fn picked(
    palette: Palette,
    scope: PaletteScope,
    input: Base,
    row: Option<PaletteIndex>,
    at: Stamp,
    params: &PaletteParams,
) -> ScopedStep {
    let command = row.and_then(|row| params.rows.get(row.0));
    let open = matches!(palette, Palette::Open { .. });
    if open && command == Some(&Command::ShowAllHits) {
        return (palette, PaletteScope::Find(HitList::Whole), vec![]);
    }
    if open && command == Some(&Command::Stage(StageCommand::Find)) {
        return to_find(palette, scope);
    }
    if let (true, Some(&Command::FindOption(option))) = (open, command) {
        return (
            palette,
            scope,
            vec![PaletteOut::Run(Command::FindOption(option))],
        );
    }
    through(palette, scope, input, at, params)
}

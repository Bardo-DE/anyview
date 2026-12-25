use super::*;
use crate::command::StageCommand;
use crate::keys::{Act, Press};
use crate::typed::TypedText;
use anyview_core::{LineIndex, MediaLength, MediaTime, Zoom};
use base_machine::machine::Machine;
use base_machine::time::stamp::Stamp;
use ui_core::vocab::{Shortcut, ShortcutKey};

const MEDIA: MediaStage = MediaStage::Opening;

/// Name, state before, input, state after, outputs.
type Case = (&'static str, Stage, StageIn, Stage, &'static [StageOut]);

const CASES: &[Case] = &[
    (
        "no stage ignores every input",
        Stage::NoStage,
        StageIn::Text(TextIn::ToggleWrap),
        Stage::NoStage,
        &[],
    ),
    (
        "the media stage steps on a media input and its outputs are lifted",
        Stage::Media(MEDIA),
        StageIn::Media(MediaIn::Player(PlayerEvent::Loaded {
            length: MediaLength(MediaTime::from_secs(10)),
        })),
        Stage::Media(MediaStage::Playing {
            at: MediaTime::from_secs(0),
            length: MediaLength(MediaTime::from_secs(10)),
        }),
        &[],
    ),
    (
        "the media stage lifts its volume output",
        Stage::Media(MEDIA),
        StageIn::Media(MediaIn::Player(PlayerEvent::TracksChanged)),
        Stage::Media(MEDIA),
        &[StageOut::Media(MediaOut::TracksChanged)],
    ),
    (
        "a result for another family's stage is ignored",
        Stage::Media(MEDIA),
        StageIn::Pdf(PdfIn::NextPage),
        Stage::Media(MEDIA),
        &[],
    ),
    (
        "the clock reaches the stage that is showing",
        Stage::Text(TextStage::Reading {
            place: TextPlace {
                line: LineIndex(3),
                wrap: Wrap::On,
                view: TextView::Source,
                scale: crate::stage::ContentScale::ACTUAL,
            },
        }),
        StageIn::Elapsed,
        Stage::Text(TextStage::Reading {
            place: TextPlace {
                line: LineIndex(3),
                wrap: Wrap::On,
                view: TextView::Source,
                scale: crate::stage::ContentScale::ACTUAL,
            },
        }),
        &[],
    ),
];

#[test]
fn every_row_of_the_table_steps_as_written() {
    let params = StageParams::default();
    for (name, from, input, state, outs) in CASES {
        let (next, out) = from.clone().step(input.clone(), Stamp(0), &params, &());
        assert_eq!(next, *state, "{name}: state");
        assert_eq!(out.as_slice(), *outs, "{name}: outputs");
        assert_eq!(next.wake(), None, "{name}: no timer");
    }
}

#[test]
fn a_family_gets_its_own_stage() {
    // name, family, stage
    let cases = [
        (
            "raster",
            StageFamily::Raster,
            Stage::Raster(RasterStage::default()),
        ),
        ("pdf", StageFamily::Pdf, Stage::Pdf(PdfStage::default())),
        (
            "media",
            StageFamily::Media,
            Stage::Media(MediaStage::Opening),
        ),
        ("peek only", StageFamily::PeekOnly, Stage::NoStage),
    ];
    for (name, family, want) in cases {
        assert_eq!(
            Stage::for_family(family, TextViews::default()),
            want,
            "{name}"
        );
    }
    assert_eq!(
        Stage::for_family(StageFamily::Text, TextViews::SourceOnly),
        Stage::Text(TextStage::opened(TextViews::SourceOnly))
    );
}

#[test]
fn a_command_means_what_the_showing_stage_makes_of_it() {
    let params = StageParams::default();
    let raster = Stage::Raster(RasterStage::default());
    let pdf = Stage::Pdf(PdfStage::default());
    let text = Stage::Text(TextStage::default());
    let media = Stage::Media(MediaStage::default());
    let table = Stage::Table(TableStage::default());
    let tree = Stage::Tree(TreeStage::default());
    // name, stage, command, input
    let cases = [
        (
            "fit on an image",
            &raster,
            StageCommand::ZoomToFit,
            Some(StageIn::Raster(RasterIn::SetZoom {
                zoom: Zoom::Fit,
                at: params.raster.centre,
            })),
        ),
        (
            "fit on a pdf",
            &pdf,
            StageCommand::ZoomToFit,
            Some(StageIn::Pdf(PdfIn::SetZoom(Zoom::Fit))),
        ),
        (
            "find on a pdf opens an empty bar",
            &pdf,
            StageCommand::Find,
            Some(StageIn::Pdf(PdfIn::Find(TypedText::EMPTY))),
        ),
        (
            "source on text",
            &text,
            StageCommand::ToggleSource,
            Some(StageIn::Text(TextIn::ToggleSource)),
        ),
        (
            "source on a pdf means nothing",
            &pdf,
            StageCommand::ToggleSource,
            None,
        ),
        (
            "play on media",
            &media,
            StageCommand::TogglePlayback,
            Some(StageIn::Media(MediaIn::Toggle)),
        ),
        (
            "zoom on media means nothing",
            &media,
            StageCommand::ZoomIn,
            None,
        ),
        (
            "zoom in on a text steps its scale",
            &text,
            StageCommand::ZoomIn,
            Some(StageIn::Text(TextIn::ZoomStep(ZoomDir::In))),
        ),
        (
            "actual size on a table",
            &table,
            StageCommand::ZoomToActual,
            Some(StageIn::Table(TableIn::ZoomActual)),
        ),
        (
            "zoom out on a tree steps its scale",
            &tree,
            StageCommand::ZoomOut,
            Some(StageIn::Tree(TreeIn::ZoomStep(ZoomDir::Out))),
        ),
        (
            "fit on a table means nothing",
            &table,
            StageCommand::ZoomToFit,
            None,
        ),
        (
            "find on a table opens an empty bar",
            &table,
            StageCommand::Find,
            Some(StageIn::Table(TableIn::Find(TypedText::EMPTY))),
        ),
        (
            "find on a tree opens an empty bar",
            &tree,
            StageCommand::Find,
            Some(StageIn::Tree(TreeIn::Find(TypedText::EMPTY))),
        ),
        (
            "next hit on a tree",
            &tree,
            StageCommand::FindNext,
            Some(StageIn::Tree(TreeIn::NextHit)),
        ),
        (
            "anything on no stage means nothing",
            &Stage::NoStage,
            StageCommand::Find,
            None,
        ),
    ];
    for (name, stage, command, want) in cases {
        assert_eq!(stage.input_for(command, &params), want, "{name}");
    }
}

#[test]
fn escape_undoes_what_the_stage_has_open() {
    let finding = Stage::Pdf(PdfStage::Finding {
        query: TypedText::from_static("cat"),
        hits: FindHits::Pending,
        view: PageView {
            page: anyview_core::PageIndex(0),
            offset: anyview_core::Permille(0),
            zoom: Zoom::Fit,
        },
    });
    assert_eq!(finding.dismissal(), Some(StageIn::Pdf(PdfIn::CloseFind)));
    assert_eq!(Stage::Pdf(PdfStage::default()).dismissal(), None);
    // A find over a table is put away before the cursor is.
    let table_finding = Stage::Table(TableStage::Selected {
        sheet: SheetNo(0),
        rows: ui_core::selection::RowSelection::single(2),
        sort: None,
        find: Some(StageFind::asked(TypedText::from_static("cat"))),
        scale: ContentScale::ACTUAL,
        cells: Default::default(),
    });
    assert_eq!(
        table_finding.dismissal(),
        Some(StageIn::Table(TableIn::CloseFind))
    );
    assert!(table_finding.is_finding());
    assert_eq!(
        table_finding
            .find_state()
            .map(|(query, hits)| (query.as_str(), hits)),
        Some(("cat", FindHits::Pending))
    );
    let tree_cursor = Stage::Tree(TreeStage::Selected {
        open: anyview_core::OpenNodes::top_level(),
        row: RowNo(2),
        find: None,
        scale: ContentScale::ACTUAL,
        edits: Default::default(),
    });
    assert_eq!(
        tree_cursor.dismissal(),
        Some(StageIn::Tree(TreeIn::Deselect))
    );
    assert!(!tree_cursor.is_finding());
    assert_eq!(Stage::NoStage.dismissal(), None);
}

#[test]
fn presses_stand_for_commands() {
    use ShortcutKey::{Char, Down, End, Home, Left, PageDown, Right, Shift, Space, Up};
    let key = |keys: &[ShortcutKey]| Press::Key(Shortcut(keys.to_vec()));
    // name, the press, command
    let cases: [(&str, Press, Option<StageCommand>); 17] = [
        ("plus", key(&[Char('+')]), Some(StageCommand::ZoomIn)),
        ("equals", key(&[Char('=')]), Some(StageCommand::ZoomIn)),
        ("minus", key(&[Char('-')]), Some(StageCommand::ZoomOut)),
        ("zero", key(&[Char('0')]), Some(StageCommand::ZoomToActual)),
        ("nine", key(&[Char('9')]), Some(StageCommand::ZoomToFit)),
        (
            "the zoom in action",
            Press::Act(Act::ZoomIn),
            Some(StageCommand::ZoomIn),
        ),
        (
            "the actual size action",
            Press::Act(Act::ZoomToActual),
            Some(StageCommand::ZoomToActual),
        ),
        ("find", Press::Act(Act::Find), Some(StageCommand::Find)),
        (
            "find previous",
            Press::Act(Act::FindPrevious),
            Some(StageCommand::FindPrevious),
        ),
        ("space", key(&[Space]), Some(StageCommand::TogglePlayback)),
        (
            "shift left seeks, bare left does not",
            key(&[Shift, Left]),
            Some(StageCommand::SeekBack),
        ),
        ("page down", key(&[PageDown]), Some(StageCommand::NextPage)),
        (
            "bare right steps a cell of a table, and walks the sequence elsewhere",
            key(&[Right]),
            Some(StageCommand::NextCell),
        ),
        (
            "home scrolls to the start of a text",
            key(&[Home]),
            Some(StageCommand::ScrollToStart),
        ),
        (
            "end scrolls to the end",
            key(&[End]),
            Some(StageCommand::ScrollToEnd),
        ),
        ("up is a line up", key(&[Up]), Some(StageCommand::LineUp)),
        (
            "down is a line down",
            key(&[Down]),
            Some(StageCommand::LineDown),
        ),
    ];
    for (name, press, want) in cases {
        assert_eq!(StageCommand::from_press(&press), want, "{name}");
    }
}

#[test]
fn only_a_stage_that_has_a_place_or_a_search_says_so_in_its_outputs() {
    use crate::stage::{FindOut, HitIndex};
    let resume = anyview_core::Resume::Text { line: LineIndex(4) };
    // name, output, the place it remembers, the search it asks for
    let cases: Vec<(
        &str,
        StageOut,
        Option<anyview_core::Resume>,
        Option<FindOut>,
    )> = vec![
        (
            "a text remembers its line",
            StageOut::Text(TextOut::Remember(resume.clone())),
            Some(resume.clone()),
            None,
        ),
        (
            "a text searches",
            StageOut::Text(TextOut::Find(FindOut::ShowHit(HitIndex(2)))),
            None,
            Some(FindOut::ShowHit(HitIndex(2))),
        ),
        (
            "a table searches",
            StageOut::Table(TableOut::Find(FindOut::ShowHit(HitIndex(1)))),
            None,
            Some(FindOut::ShowHit(HitIndex(1))),
        ),
        (
            "a tree searches",
            StageOut::Tree(TreeOut::Find(FindOut::Clear)),
            None,
            Some(FindOut::Clear),
        ),
        (
            "a text scrolling is neither",
            StageOut::Text(TextOut::ScrollTo(LineIndex(4))),
            None,
            None,
        ),
        (
            "a picture remembers its zoom",
            StageOut::Raster(RasterOut::Remember(anyview_core::Resume::Nothing)),
            Some(anyview_core::Resume::Nothing),
            None,
        ),
        (
            "a recording asks for neither",
            StageOut::Media(MediaOut::TracksChanged),
            None,
            None,
        ),
    ];
    for (name, out, remembered, find) in cases {
        assert_eq!(out.remembered(), remembered.as_ref(), "{name}: place");
        assert_eq!(out.find(), find.as_ref(), "{name}: search");
    }
}

#[test]
fn a_find_holds_the_keys_only_while_it_is_up() {
    let finding = Stage::Text(TextStage::Finding {
        query: TypedText::EMPTY,
        hits: FindHits::Idle,
        place: TextPlace {
            line: LineIndex(0),
            wrap: Wrap::On,
            view: TextView::Source,
            scale: crate::stage::ContentScale::ACTUAL,
        },
    });
    assert!(finding.is_finding());
    assert!(!Stage::default().is_finding());
    assert!(!Stage::Text(TextStage::default()).is_finding());
}

#[test]
fn the_line_and_edge_keys_scroll_a_pdf_as_they_scroll_a_text() {
    use super::pdf::PdfIn;
    use anyview_core::{PageCount, PageIndex, Permille, Zoom};
    let params = StageParams {
        pdf: super::pdf::PdfParams {
            pages: PageCount::new(5).unwrap(),
            ..super::pdf::PdfParams::default()
        },
        ..StageParams::default()
    };
    let stage = Stage::Pdf(super::pdf::PdfStage::Reading {
        view: super::pdf::PageView {
            page: PageIndex(1),
            offset: Permille(500),
            zoom: Zoom::Fit,
        },
    });
    let to = |page, offset| {
        Some(StageIn::Pdf(PdfIn::GoTo(super::pdf::Destination {
            page: PageIndex(page),
            offset: Permille(offset),
        })))
    };
    // name, command, input
    let cases = [
        ("a line down", StageCommand::LineDown, to(1, 580)),
        ("a line up", StageCommand::LineUp, to(1, 420)),
        ("home", StageCommand::ScrollToStart, to(0, 0)),
        ("end", StageCommand::ScrollToEnd, to(4, 0)),
    ];
    for (name, command, want) in cases {
        assert_eq!(stage.input_for(command, &params), want, "{name}");
    }
}

#[test]
fn editing_commands_are_offered_only_where_the_open_file_takes_them() {
    use crate::stage::data_edits::{
        DataEdits, EditDepth, EditLog, EditSessionIn, TypingIn, TypingSeed,
    };
    let saved = Stage::Table(TableStage::Selected {
        sheet: SheetNo(0),
        rows: ui_core::selection::RowSelection::single(2),
        sort: None,
        find: None,
        scale: ContentScale::ACTUAL,
        cells: Cells::NONE,
    });
    let unsaved = Stage::Table(TableStage::Selected {
        sheet: SheetNo(0),
        rows: ui_core::selection::RowSelection::single(2),
        sort: None,
        find: None,
        scale: ContentScale::ACTUAL,
        cells: Cells {
            focus: CellFocus::Row,
            edits: DataEdits {
                log: EditLog {
                    changes: Changes::Unsaved,
                    undo: EditDepth(1),
                    ..EditLog::NONE
                },
                typing: TypingState::Idle,
            },
        },
    });
    let node = Stage::Tree(TreeStage::Selected {
        open: anyview_core::OpenNodes::top_level(),
        row: RowNo(2),
        find: None,
        scale: ContentScale::ACTUAL,
        edits: DataEdits::NONE,
    });
    let editable = StageParams {
        table: TableParams {
            editable: Editable::Yes,
            ..TableParams::default()
        },
        tree: TreeParams {
            editable: Editable::Yes,
            under: NodeUnder::Scalar,
            key: KeyUnder::Present,
            ..TreeParams::default()
        },
        ..StageParams::default()
    };
    let read_only = StageParams::default();
    let value = TypingIn::Begin(TypingSeed::Existing);
    let table = |input| Some(StageIn::Table(input));
    let tree = |input| Some(StageIn::Tree(input));
    // name, stage, parameters, command, input
    let cases: Vec<(&str, &Stage, &StageParams, StageCommand, Option<StageIn>)> = vec![
        (
            "return types into the picked cell",
            &saved,
            &editable,
            StageCommand::Edit,
            table(TableIn::Typing(value.clone())),
        ),
        (
            "a file that cannot be edited offers no typing",
            &saved,
            &read_only,
            StageCommand::Edit,
            None,
        ),
        (
            "nor an arrow between cells",
            &saved,
            &read_only,
            StageCommand::NextCell,
            None,
        ),
        (
            "an arrow steps between cells",
            &saved,
            &editable,
            StageCommand::NextCell,
            table(TableIn::StepCell(CellStep::Right)),
        ),
        (
            "a row is added and the picked rows taken away",
            &saved,
            &editable,
            StageCommand::AddRow,
            table(TableIn::AddRow),
        ),
        (
            "taken away",
            &saved,
            &editable,
            StageCommand::DeletePicked,
            table(TableIn::DeleteRows),
        ),
        (
            "save waits for changes",
            &saved,
            &editable,
            StageCommand::Save,
            None,
        ),
        (
            "save with changes",
            &unsaved,
            &editable,
            StageCommand::Save,
            table(TableIn::Session(EditSessionIn::Save)),
        ),
        (
            "a table has no node to add",
            &saved,
            &editable,
            StageCommand::AddItem,
            None,
        ),
        (
            "return types into a value of the tree",
            &node,
            &editable,
            StageCommand::Edit,
            tree(TreeIn::Typing(value)),
        ),
        (
            "shift return renames the key",
            &node,
            &editable,
            StageCommand::RenameKey,
            tree(TreeIn::RenameKey),
        ),
        (
            "a node is added",
            &node,
            &editable,
            StageCommand::AddItem,
            tree(TreeIn::AddItem),
        ),
        (
            "and taken away",
            &node,
            &editable,
            StageCommand::DeletePicked,
            tree(TreeIn::DeleteItem),
        ),
        (
            "a tree offers nothing on a file that cannot be edited",
            &node,
            &read_only,
            StageCommand::AddItem,
            None,
        ),
    ];
    for (name, stage, params, command, want) in cases {
        assert_eq!(stage.input_for(command, params), want, "{name}");
    }
}

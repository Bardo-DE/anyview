use super::support::*;
use crate::SaveEnd;
use crate::chrome::*;
use crate::hand::{HandIn, Tool};
use crate::keys::{Act, Press};
use crate::load::*;
use crate::navigate::*;
use crate::palette::*;
use crate::panel::*;
use crate::presentation::*;
use crate::sheet::{Sheet, SheetIn};
use crate::stage::*;
use crate::testing::settle;
use crate::typed::TypedText;
use crate::viewer::*;
use crate::{Command, FindOption};
use anyview_core::*;
use base_machine::machine::Machine;
use base_machine::time::stamp::Stamp;
use ui_core::vocab::{Shortcut, ShortcutKey};

fn path(text: &str) -> FilePath {
    FilePath::new(text).unwrap()
}

fn key(keys: &[ShortcutKey]) -> ViewerIn {
    ViewerIn::Key(Press::Key(Shortcut(keys.to_vec())))
}

fn act(act: Act) -> ViewerIn {
    ViewerIn::Key(Press::Act(act))
}

#[test]
fn opening_a_file_probes_it_and_drops_the_stage_of_the_last_one() {
    let params = params();
    let viewer = Viewer {
        stage: image(),
        ..Viewer::default()
    };
    let (viewer, outs) = viewer.step(ViewerIn::Open(path("/a.png")), Stamp(0), &(), &params);
    assert_eq!(
        outs,
        vec![ViewerOut::Probe {
            ticket: Ticket(1),
            path: path("/a.png")
        }]
    );
    assert_eq!(viewer.stage, Stage::NoStage);
    // A second open abandons the first: the old ticket is cancelled and a new one probed.
    let (viewer, outs) = viewer.step(ViewerIn::Open(path("/b.png")), Stamp(1), &(), &params);
    assert_eq!(
        outs,
        vec![
            ViewerOut::Load(LoadOut::Cancel(Ticket(1))),
            ViewerOut::Probe {
                ticket: Ticket(2),
                path: path("/b.png")
            },
        ]
    );
    // The first file's probe answers late and changes nothing.
    let late = ViewerIn::Load(LoadIn::Probed {
        ticket: Ticket(1),
        flow: LoadFlow::OpenOnly,
        stage: StageFamily::Media,
    });
    let (after, outs) = viewer.clone().step(late, Stamp(2), &(), &params);
    assert_eq!((after, outs), (viewer, vec![]));
}

#[test]
fn the_arrow_keys_walk_the_sequence_and_preload_around_the_new_file() {
    let params = params();
    let files = NonEmpty::from_vec(vec![path("/a.png"), path("/b.png"), path("/c.png")]).unwrap();
    let sequence =
        Sequence::starting_at(files, &path("/a.png"), SequenceOrigin::Selection).unwrap();
    let (viewer, _) = Viewer::default().step(
        ViewerIn::Navigate(NavigateIn::Start(sequence)),
        Stamp(0),
        &(),
        &params,
    );
    let (viewer, outs) = viewer.step(key(&[ShortcutKey::Right]), Stamp(1), &(), &params);
    assert_eq!(
        outs,
        vec![
            ViewerOut::Probe {
                ticket: Ticket(1),
                path: path("/b.png")
            },
            ViewerOut::Preload(anyview_core::Neighbours {
                previous: Some(path("/a.png")),
                next: Some(path("/c.png")),
            }),
        ]
    );
    assert_eq!(viewer.load, Load::Probing { ticket: Ticket(1) });
}

/// The viewer after `keys`, and what it asked for.
fn pressed(viewer: Viewer, keys: &[ShortcutKey], at: u64) -> (Viewer, Vec<ViewerOut>) {
    viewer.step(key(keys), Stamp(at), &(), &params())
}

/// The viewer after the chord of `action`, and what it asked for.
fn acted(viewer: Viewer, action: Act, at: u64) -> (Viewer, Vec<ViewerOut>) {
    viewer.step(act(action), Stamp(at), &(), &params())
}

#[test]
fn keys_open_and_close_the_regions_in_the_order_they_are_open() {
    use ShortcutKey::Escape;
    // The palette's action opens it; Esc closes it, and only it.
    let (viewer, outs) = acted(Viewer::default(), Act::Palette, 0);
    assert_eq!(outs, vec![ViewerOut::Palette(PaletteOut::Opened), FADE_IN]);
    assert_eq!(viewer.palette, palette_on(0));
    let (viewer, _) = pressed(viewer, &[Escape], 1);
    assert_eq!(viewer.palette, Palette::Closed);
    // Info shows the info tab; Esc leaves it open, and Toggle Sidebar hides it.
    let (viewer, outs) = acted(viewer, Act::Info, 2);
    assert_eq!(
        outs,
        vec![
            ViewerOut::Panel(PanelOut::Show(PanelTab::Info)),
            ViewerOut::PanelSaid {
                panel: Panel::Shown {
                    tab: PanelTab::Info
                },
                last: Some(PanelTab::Info),
            },
        ]
    );
    let (viewer, outs) = pressed(viewer, &[Escape], 3);
    assert_eq!(outs, vec![]);
    let (viewer, outs) = acted(viewer, Act::ToggleSidebar, 4);
    assert_eq!(outs[0], ViewerOut::Panel(PanelOut::Hide));
    // With nothing open Esc does nothing in a window, and Close closes it.
    let (viewer, outs) = pressed(viewer, &[Escape], 5);
    assert_eq!(outs, vec![]);
    let (_, outs) = acted(viewer, Act::Close, 6);
    assert_eq!(outs, vec![ViewerOut::CloseWindow]);
}

fn reading_text() -> Stage {
    Stage::Text(TextStage::Reading {
        place: TextPlace {
            line: LineIndex(0),
            wrap: Wrap::On,
            view: TextView::Source,
            scale: crate::stage::ContentScale::ACTUAL,
        },
    })
}

#[test]
fn find_opens_the_palette_as_a_find_that_searches_what_is_typed_and_escape_puts_away() {
    use ShortcutKey::Escape;
    let viewer = Viewer {
        stage: reading_text(),
        ..Viewer::default()
    };
    let (viewer, outs) = acted(viewer, Act::Find, 0);
    assert_eq!(
        viewer.palette,
        Palette::open(TypedText::EMPTY, PaletteIndex(0))
    );
    assert_eq!(viewer.palette_scope, PaletteScope::Find(HitList::Brief));
    assert!(outs.contains(&ViewerOut::Palette(PaletteOut::Opened)));
    assert_eq!(
        viewer.stage,
        reading_text(),
        "nothing is searched before something is typed"
    );
    let (viewer, outs) = viewer.step(
        ViewerIn::Palette(PaletteIn::Typed(TypedText::new("fox"))),
        Stamp(1),
        &(),
        &params(),
    );
    assert!(matches!(
        viewer.stage,
        Stage::Text(TextStage::Finding { .. })
    ));
    assert!(
        outs.contains(&ViewerOut::Stage(StageOut::Text(TextOut::Find(
            FindOut::Search(TypedText::new("fox"))
        ))))
    );
    let (viewer, outs) = pressed(viewer, &[Escape], 2);
    assert_eq!(viewer.palette, Palette::Closed);
    assert!(matches!(
        viewer.stage,
        Stage::Text(TextStage::Reading { .. })
    ));
    assert!(
        outs.contains(&ViewerOut::Stage(StageOut::Text(TextOut::Find(
            FindOut::Clear
        ))))
    );
}

#[test]
fn a_find_option_is_kept_for_the_window_and_searches_the_find_again_with_the_palette_up() {
    let mut params = params();
    params.palette.rows = vec![Command::FindOption(FindOption::MatchCase)];
    let viewer = Viewer {
        stage: Stage::Text(TextStage::Finding {
            query: TypedText::new("fox"),
            hits: FindHits::answered(HitCount(3), HitIndex(0)),
            place: TextPlace {
                line: LineIndex(0),
                wrap: Wrap::On,
                view: TextView::Source,
                scale: crate::stage::ContentScale::ACTUAL,
            },
        }),
        palette: Palette::open(TypedText::new("fox"), PaletteIndex(0)),
        palette_scope: PaletteScope::Find(HitList::Brief),
        ..Viewer::default()
    };
    assert_eq!(viewer.find_options, FindOptions::default());
    let (viewer, outs) = viewer.step(key(&[ShortcutKey::Enter]), Stamp(0), &(), &params);
    assert!(FindOption::MatchCase.is_on(viewer.find_options));
    assert!(!FindOption::WholeWords.is_on(viewer.find_options));
    assert!(
        matches!(viewer.palette, Palette::Open { .. }),
        "it stays up"
    );
    assert!(
        outs.contains(&ViewerOut::Stage(StageOut::Text(TextOut::Find(
            FindOut::Search(TypedText::new("fox"))
        )))),
        "the find searches again: {outs:?}"
    );
    let (viewer, _) = viewer.step(
        ViewerIn::Run(Command::FindOption(FindOption::MatchCase)),
        Stamp(1),
        &(),
        &params,
    );
    assert_eq!(
        viewer.find_options,
        FindOptions::default(),
        "it switches back"
    );
}

#[test]
fn the_highlight_over_a_hit_makes_it_current_and_enter_leaves_the_find_up_to_step() {
    use ShortcutKey::{Down, Enter};
    let mut params = params();
    params.palette.rows = (0..3).map(|at| Command::FindHit(HitIndex(at))).collect();
    let place = TextPlace {
        line: LineIndex(0),
        wrap: Wrap::On,
        view: TextView::Source,
        scale: crate::stage::ContentScale::ACTUAL,
    };
    let viewer = Viewer {
        stage: Stage::Text(TextStage::Finding {
            query: TypedText::new("fox"),
            hits: FindHits::answered(HitCount(3), HitIndex(0)),
            place,
        }),
        palette: Palette::open(TypedText::new("fox"), PaletteIndex(0)),
        palette_scope: PaletteScope::Find(HitList::Brief),
        ..Viewer::default()
    };
    let (viewer, outs) = viewer.step(key(&[Down]), Stamp(0), &(), &params);
    let Stage::Text(TextStage::Finding { hits, .. }) = &viewer.stage else {
        panic!("the find is still up: {:?}", viewer.stage);
    };
    assert_eq!(
        hits.current(),
        Some(HitIndex(1)),
        "the highlighted hit is current"
    );
    assert!(
        outs.contains(&ViewerOut::Stage(StageOut::Text(TextOut::Find(
            FindOut::ShowHit(HitIndex(1))
        ))))
    );
    let (viewer, _) = viewer.step(key(&[Enter]), Stamp(1), &(), &params);
    assert_eq!(viewer.palette, Palette::Closed);
    assert!(
        matches!(viewer.stage, Stage::Text(TextStage::Finding { .. })),
        "Enter jumps and closes; the marks stay for the next and previous keys"
    );
}

#[test]
fn escape_closes_a_quick_look_leaves_a_window_and_unfocuses_a_pane() {
    let params = params();
    let esc = || key(&[ShortcutKey::Escape]);
    let (_, peek) = Viewer::launched(Presentation::Peek).step(esc(), Stamp(0), &(), &params);
    assert_eq!(peek, vec![ViewerOut::CloseWindow]);
    for presentation in [
        Presentation::Window,
        Presentation::Mini,
        Presentation::Background,
    ] {
        let (_, outs) = Viewer::launched(presentation).step(esc(), Stamp(0), &(), &params);
        assert_eq!(outs, vec![], "{presentation:?}");
    }
    let (pane, outs) = Viewer::launched(Presentation::Pane).step(esc(), Stamp(0), &(), &params);
    assert_eq!(
        outs,
        vec![ViewerOut::Unfocus],
        "a pane is never closed by a key"
    );
    assert_eq!(pane.presentation, Presentation::Pane);
}

#[test]
fn a_pane_opens_no_palette_and_no_sheet_and_hands_the_file_actions_to_its_host() {
    let params = params();
    let pane = || Viewer::launched(Presentation::Pane);
    for input in [
        ViewerIn::Palette(PaletteIn::Open),
        ViewerIn::Sheet(SheetIn::AskTrash),
        ViewerIn::Key(Press::Act(Act::Palette)),
    ] {
        let (viewer, outs) = pane().step(input.clone(), Stamp(0), &(), &params);
        assert_eq!(viewer, pane(), "{input:?}");
        assert_eq!(outs, vec![], "{input:?}");
    }
    let (viewer, outs) = pane().step(
        ViewerIn::Run(Command::File(FileAction::MoveToTrash)),
        Stamp(0),
        &(),
        &params,
    );
    assert_eq!(viewer.sheet, Sheet::Closed, "no sheet asks");
    assert_eq!(outs, vec![ViewerOut::Run(FileAction::MoveToTrash)]);
}

#[test]
fn a_viewer_at_rest_runs_no_timer_and_the_chrome_sets_the_only_wake() {
    let params = params();
    assert_eq!(Viewer::default().wake(), None);
    let (viewer, _) = Viewer::default().step(
        ViewerIn::Chrome(ChromeIn::PointerMoved(Zone::Content)),
        Stamp(1000),
        &(),
        &params,
    );
    assert_eq!(viewer.wake(), Some(Stamp(1150)));
}

#[test]
fn the_chrome_hides_through_the_root_at_exactly_the_idle_deadline() {
    let params = params();
    let (viewer, _) = Viewer::default().step(
        ViewerIn::Chrome(ChromeIn::PointerMoved(Zone::Content)),
        Stamp(1000),
        &(),
        &params,
    );
    let (rest, log) = settle(viewer, &(), &params, 10);
    assert_eq!(rest, Viewer::default());
    let fade_out = ViewerOut::Chrome(ChromeOut::Fade {
        shown: false,
        over: QUICK,
    });
    assert_eq!(log, vec![(Stamp(3150), fade_out)]);
}

/// What the sheet asked of the window in `outs`, in order.
fn sheet_outs(outs: &[ViewerOut]) -> Vec<crate::sheet::SheetOut> {
    outs.iter()
        .filter_map(|out| {
            if let ViewerOut::Sheet(out) = out {
                Some(out.clone())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn an_install_button_opens_the_question_and_the_sheet_then_takes_the_keys() {
    use crate::command::Command;
    use crate::sheet::{HelperEnd, HelperPhase, Sheet, SheetIn, SheetOut};
    let params = params();
    let helper = Helper::HeicDecode;
    let viewer = Viewer {
        stage: image(),
        ..Viewer::default()
    };
    let (viewer, outs) = viewer.step(
        ViewerIn::Run(Command::Install(helper)),
        Stamp(0),
        &(),
        &params,
    );
    assert_eq!(
        viewer.sheet,
        Sheet::Helper {
            helper,
            phase: HelperPhase::Ask
        }
    );
    assert_eq!(sheet_outs(&outs), [SheetOut::Opened]);
    assert!(
        matches!(&viewer.chrome, Chrome::Pinned { by } if *by == PinReasons::of(PinReason::MenuOpen)),
        "the chrome is held while the sheet is up: {:?}",
        viewer.chrome
    );

    // Return installs, as the default button does.
    let (viewer, outs) = viewer.step(key(&[ShortcutKey::Enter]), Stamp(0), &(), &params);
    assert_eq!(sheet_outs(&outs), [SheetOut::Provide(helper)]);

    // The host's answer reopens the file, and the sheet is gone.
    let (viewer, outs) = viewer.step(
        ViewerIn::Sheet(SheetIn::HelperEnded(helper, HelperEnd::Installed)),
        Stamp(0),
        &(),
        &params,
    );
    assert_eq!(viewer.sheet, Sheet::Closed);
    assert_eq!(sheet_outs(&outs), [SheetOut::Reopen, SheetOut::Closed]);
}

#[test]
fn escape_is_not_now_and_asks_nothing() {
    use crate::command::Command;
    use crate::sheet::{Sheet, SheetOut};
    let params = params();
    let viewer = Viewer {
        stage: image(),
        ..Viewer::default()
    };
    let (viewer, _) = viewer.step(
        ViewerIn::Run(Command::Install(Helper::VideoPlayback)),
        Stamp(0),
        &(),
        &params,
    );
    let (viewer, outs) = viewer.step(key(&[ShortcutKey::Escape]), Stamp(0), &(), &params);
    assert_eq!(viewer.sheet, Sheet::Closed);
    assert_eq!(sheet_outs(&outs), [SheetOut::Closed]);
}

/// Every way a different file can come on screen: the same root input path, whatever the source.
fn arrivals() -> Vec<(&'static str, ViewerIn)> {
    vec![
        ("an open", ViewerIn::Open(path("/b.png"))),
        ("a drop", ViewerIn::Dropped(vec![path("/b.png")])),
        ("a chooser", ViewerIn::Chosen(vec![path("/b.png")])),
    ]
}

#[test]
fn a_different_file_starts_with_no_menu_palette_sheet_or_framing_of_the_last() {
    use crate::context::{ContextMenu, Spot};
    use crate::sheet::Sheet;
    let params = params();
    for (name, arrival) in arrivals() {
        let viewer = Viewer {
            stage: Stage::Raster(RasterStage::Zoomed {
                turn: QuarterTurn::Quarter,
                zoom: Zoom::Scale(Permille(2000)),
                centre: DocPoint {
                    x: DocUnit(40),
                    y: DocUnit(50),
                },
                anim: Animation::Still,
            }),
            palette: palette_on(1),
            context: ContextMenu::Open {
                at: Spot { x: 10, y: 10 },
            },
            sheet: Sheet::ConfirmTrash,
            ..Viewer::default()
        };
        let (after, _) = viewer.step(arrival, Stamp(0), &(), &params);
        assert_eq!(after.stage, Stage::NoStage, "{name}: the framing");
        assert_eq!(after.palette, Palette::Closed, "{name}: the palette");
        assert_eq!(after.context, ContextMenu::Closed, "{name}: the menu");
        assert_eq!(after.sheet, Sheet::Closed, "{name}: the sheet");
    }
}

#[test]
fn an_arrow_onto_another_file_closes_the_menu_and_the_palette_too() {
    use crate::context::{ContextMenu, Spot};
    let params = params();
    let files = NonEmpty::from_vec(vec![path("/a.png"), path("/b.png")]).unwrap();
    let sequence =
        Sequence::starting_at(files, &path("/a.png"), SequenceOrigin::Selection).unwrap();
    let (viewer, _) = Viewer::default().step(
        ViewerIn::Navigate(NavigateIn::Start(sequence)),
        Stamp(0),
        &(),
        &params,
    );
    let viewer = Viewer {
        context: ContextMenu::Open {
            at: Spot { x: 1, y: 1 },
        },
        ..viewer
    };
    // The menu swallows keys, so the walk is driven as the window's buttons do.
    let (after, _) = viewer.step(ViewerIn::Navigate(NavigateIn::Next), Stamp(1), &(), &params);
    assert_eq!(after.context, ContextMenu::Closed);
}

#[test]
fn pan_is_the_tool_until_chosen_otherwise_and_the_choice_goes_with_the_person_to_the_next_file() {
    let params = params();
    let viewer = Viewer {
        stage: image(),
        ..Viewer::default()
    };
    assert_eq!(viewer.hand.tool, Tool::Pan, "a drag pans from the start");
    let (viewer, _) = viewer.step(key(&[ShortcutKey::Char('h')]), Stamp(0), &(), &params);
    assert_eq!(viewer.hand.tool, Tool::Select, "H is the other tool");
    assert!(!viewer.hand.pans());
    let (viewer, outs) = viewer.step(key(&[ShortcutKey::Space]), Stamp(1), &(), &params);
    assert!(outs.is_empty());
    assert!(viewer.hand.pans(), "Space held is the hand over Select");
    let (viewer, _) = viewer.step(ViewerIn::Hand(HandIn::SpaceUp), Stamp(2), &(), &params);
    assert!(!viewer.hand.pans(), "released");
    let (viewer, _) = viewer.step(
        ViewerIn::Run(Command::UseTool(Tool::Pan)),
        Stamp(3),
        &(),
        &params,
    );
    assert!(viewer.hand.pans(), "the palette's row chooses it");
    let (viewer, _) = viewer.step(
        ViewerIn::Run(Command::UseTool(Tool::Select)),
        Stamp(4),
        &(),
        &params,
    );
    let (viewer, _) = viewer.step(key(&[ShortcutKey::Space]), Stamp(5), &(), &params);
    let (viewer, _) = viewer.step(ViewerIn::Open(path("/b.png")), Stamp(6), &(), &params);
    assert_eq!(
        viewer.hand.tool,
        Tool::Select,
        "the tool goes with the person to another file"
    );
    assert!(
        !viewer.hand.pans(),
        "a Space held on the file left is let go"
    );
    // Text has no hand: Space and H do nothing to it.
    let text = Viewer {
        stage: Stage::Text(TextStage::default()),
        ..Viewer::default()
    };
    let (text, _) = text.step(key(&[ShortcutKey::Char('h')]), Stamp(0), &(), &params);
    assert_eq!(text.hand.tool, Tool::Pan, "H changed nothing on text");
}

fn editing_text(changes: Changes, outside: Outside) -> Viewer {
    Viewer {
        stage: Stage::Text(TextStage::Editing {
            place: TextPlace {
                line: LineIndex(0),
                wrap: Wrap::On,
                view: TextView::Source,
                scale: crate::stage::ContentScale::ACTUAL,
            },
            edited: Edited { changes, outside },
            find: None,
        }),
        ..Viewer::default()
    }
}

fn probes(outs: &[ViewerOut], file: &str) -> bool {
    outs.iter()
        .any(|out| matches!(out, ViewerOut::Probe { path: at, .. } if *at == path(file)))
}

#[test]
fn leaving_a_text_with_unsaved_changes_asks_first_and_goes_on_once_the_text_is_kept_or_let_go() {
    use crate::sheet::{Departure, Sheet, SheetIn};
    let params = params();
    let editing = editing_text(Changes::Unsaved, Outside::Unchanged);
    let step = |viewer: Viewer, input: ViewerIn| viewer.step(input, Stamp(0), &(), &params);
    let there = Departure::Open(path("/b.txt"));
    // Another file asked for is held back by the question.
    let (asked, outs) = step(editing.clone(), ViewerIn::Open(path("/b.txt")));
    assert_eq!(asked.sheet, Sheet::Unsaved(there.clone()));
    assert!(!probes(&outs, "/b.txt"), "nothing is opened yet");
    // Cancel stays where the person was.
    let (cancelled, outs) = step(asked.clone(), ViewerIn::Sheet(SheetIn::Cancel));
    assert_eq!(cancelled.sheet, Sheet::Closed);
    assert_eq!(cancelled.stage, editing.stage);
    assert!(!probes(&outs, "/b.txt"));
    // Don't Save lets the text go and opens the file.
    let (_, outs) = step(asked.clone(), ViewerIn::Sheet(SheetIn::Discard));
    assert!(probes(&outs, "/b.txt"));
    // Save asks the stage to write, and the file is opened only when the host says it has.
    let (saving, outs) = step(asked, ViewerIn::Sheet(SheetIn::Confirm));
    assert!(outs.contains(&ViewerOut::Stage(StageOut::Text(TextOut::Save))));
    assert!(!probes(&outs, "/b.txt"), "the open waits for the host");
    assert_eq!(saving.after_save, Some(there));
    let (refused, _) = step(saving.clone(), ViewerIn::Saved(SaveEnd::Refused));
    assert_eq!(refused.after_save, None, "a refused save opens nothing");
    assert_eq!(refused.stage, editing.stage);
    let (written, _) = step(
        saving,
        ViewerIn::Stage(StageIn::Text(TextIn::Edited(Changes::Saved))),
    );
    let (_, outs) = step(written, ViewerIn::Saved(SaveEnd::Written));
    assert!(
        probes(&outs, "/b.txt"),
        "the text is in the file: the open goes ahead"
    );
}

#[test]
fn closing_finishing_and_saving_a_text_ask_when_a_question_is_due() {
    use crate::sheet::{Departure, Sheet};
    let params = params();
    let step = |viewer: Viewer, input: ViewerIn| viewer.step(input, Stamp(0), &(), &params);
    let unsaved = editing_text(Changes::Unsaved, Outside::Unchanged);
    let (closing, outs) = step(unsaved.clone(), act(Act::Close));
    assert_eq!(
        closing.sheet,
        Sheet::Unsaved(Departure::Close),
        "Close asks"
    );
    assert!(!outs.contains(&ViewerOut::CloseWindow));
    // The window's own close button asks as ⌘W does, once.
    let (requested, outs) = step(unsaved.clone(), ViewerIn::CloseRequested);
    assert_eq!(requested.sheet, closing.sheet, "a close request asks");
    assert!(!outs.contains(&ViewerOut::CloseWindow));
    let (again, outs) = step(requested.clone(), ViewerIn::CloseRequested);
    assert_eq!(again, requested, "a second request leaves the question up");
    assert!(outs.is_empty());
    let (done, _) = step(
        unsaved,
        ViewerIn::Run(Command::Stage(crate::StageCommand::Done)),
    );
    assert_eq!(done.sheet, Sheet::Unsaved(Departure::Finish), "Done asks");
    let saved = editing_text(Changes::Saved, Outside::Unchanged);
    let (_, outs) = step(saved.clone(), act(Act::Close));
    assert!(
        outs.contains(&ViewerOut::CloseWindow),
        "a saved text closes at once"
    );
    let (_, outs) = step(saved.clone(), ViewerIn::CloseRequested);
    assert!(
        outs.contains(&ViewerOut::CloseWindow),
        "so does a close request with nothing to save"
    );
    let (finished, outs) = step(
        saved,
        ViewerIn::Run(Command::Stage(crate::StageCommand::Done)),
    );
    assert_eq!(finished.sheet, Sheet::Closed);
    assert!(outs.contains(&ViewerOut::Stage(StageOut::Text(TextOut::EndEdit))));
    let (saving, outs) = step(
        editing_text(Changes::Unsaved, Outside::Unchanged),
        act(Act::Save),
    );
    assert_eq!(saving.sheet, Sheet::Closed);
    assert!(outs.contains(&ViewerOut::Stage(StageOut::Text(TextOut::Save))));
    let (replacing, _) = step(
        editing_text(Changes::Unsaved, Outside::Changed),
        act(Act::Save),
    );
    assert_eq!(
        replacing.sheet,
        Sheet::ConfirmReplace,
        "saving over another program's changes asks first"
    );
}

fn table_with(log: EditLog) -> Viewer {
    Viewer {
        stage: Stage::Table(TableStage::Selected {
            sheet: SheetNo(0),
            rows: ui_core::selection::RowSelection::single(1),
            sort: None,
            find: None,
            scale: crate::stage::ContentScale::ACTUAL,
            cells: Cells {
                focus: CellFocus::Row,
                edits: DataEdits {
                    log,
                    typing: TypingState::Idle,
                },
            },
        }),
        ..Viewer::default()
    }
}

#[test]
fn a_table_with_unsaved_edits_asks_before_it_is_left_and_takes_undo_for_its_edits() {
    use crate::edits::Rewind;
    use crate::sheet::{Departure, Sheet, SheetIn};
    let params = params();
    let step = |viewer: Viewer, input: ViewerIn| viewer.step(input, Stamp(0), &(), &params);
    let edited = EditLog {
        changes: Changes::Unsaved,
        undo: EditDepth(1),
        ..EditLog::NONE
    };
    let there = Departure::Open(path("/b.csv"));
    let (asked, outs) = step(table_with(edited), ViewerIn::Open(path("/b.csv")));
    assert_eq!(asked.sheet, Sheet::Unsaved(there.clone()));
    assert!(!probes(&outs, "/b.csv"), "nothing is opened yet");
    // Don't Save lets the edits go and opens the file.
    let (_, outs) = step(asked.clone(), ViewerIn::Sheet(SheetIn::Discard));
    assert!(probes(&outs, "/b.csv"));
    assert!(
        outs.contains(&ViewerOut::Stage(StageOut::Table(TableOut::Session(
            EditSessionOut::Discard
        ))))
    );
    // Save asks the stage to write them, and the file is opened once the host says it has.
    let (saving, outs) = step(asked, ViewerIn::Sheet(SheetIn::Confirm));
    assert!(
        outs.contains(&ViewerOut::Stage(StageOut::Table(TableOut::Session(
            EditSessionOut::Save
        ))))
    );
    assert_eq!(saving.after_save, Some(there));
    let (written, _) = step(
        saving,
        ViewerIn::Stage(StageIn::Table(TableIn::Session(EditSessionIn::Logged(
            EditLog::NONE,
        )))),
    );
    let (_, outs) = step(written, ViewerIn::Saved(SaveEnd::Written));
    assert!(probes(&outs, "/b.csv"), "the edits are in the file");
    // Undo takes back the edit of the cells; with none held it is the last save that is.
    let (_, outs) = step(table_with(edited), act(Act::Undo));
    assert!(
        outs.contains(&ViewerOut::Stage(StageOut::Table(TableOut::Session(
            EditSessionOut::Rewind(Rewind::Undo)
        ))))
    );
    let (_, outs) = step(table_with(EditLog::NONE), act(Act::Undo));
    assert!(outs.contains(&ViewerOut::Rewind(Rewind::Undo)));
}

#[test]
fn a_toggle_reopens_the_sidebar_on_the_view_it_was_last_on() {
    let (viewer, _) = Viewer::default().step(
        ViewerIn::Panel(PanelIn::Choose(PanelTab::Tracks)),
        Stamp(0),
        &(),
        &params(),
    );
    let (viewer, _) = viewer.step(ViewerIn::Panel(PanelIn::Close), Stamp(1), &(), &params());
    let (viewer, outs) = viewer.step(ViewerIn::Panel(PanelIn::Toggle), Stamp(2), &(), &params());
    assert_eq!(
        viewer.panel,
        Panel::Shown {
            tab: PanelTab::Tracks
        }
    );
    assert_eq!(outs[0], ViewerOut::Panel(PanelOut::Show(PanelTab::Tracks)));
}

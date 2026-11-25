//! The side panel's tabs for a recording: the tracks and the speed, and the chapters. Every row
//! hands the stage machine an input; the lists are what the player last reported.

use super::doc::MediaDoc;
use super::live::MediaLive;
use crate::families::view::{Held, StageCx};
use crate::{MediaIn, PanelTab, StageIn, TrackKind};
use anyview_core::{MediaTime, MediaTrack, Speed, StreamKind, TrackChoice};
use dioxus::prelude::*;
use std::sync::Arc;
use ui_components::components::menus::pop_up_button::PopUpButton;
use ui_components::prelude::{Common, MenuItem, Row};
use ui_core::vocab::RowState;

/// The panel's body for `tab`, when the recording has something for it beyond its facts.
pub(super) fn body(doc: &Arc<MediaDoc>, tab: PanelTab, cx: &StageCx) -> Option<Element> {
    match tab {
        PanelTab::Tracks => Some(rsx! { Tracks { doc: Held(Arc::clone(doc)), cx: cx.clone() } }),
        PanelTab::Contents => {
            Some(rsx! { Chapters { doc: Held(Arc::clone(doc)), cx: cx.clone() } })
        }
        PanelTab::Info | PanelTab::Thumbnails | PanelTab::Sheets => None,
    }
}

/// `1.25×`: a speed as a person says it.
pub(super) fn speed_text(speed: Speed) -> String {
    let thousandths = speed.thousandths();
    let (whole, fraction) = (thousandths / 1000, thousandths % 1000);
    let digits = format!("{fraction:03}");
    let digits = digits.trim_end_matches('0');
    match digits.is_empty() {
        true => format!("{whole}×"),
        false => format!("{whole}.{digits}×"),
    }
}

/// `1:05`, or `1:02:03` from one hour.
pub(super) fn clock_text(at: MediaTime) -> String {
    let secs = at.0 / 1_000_000;
    let (hours, minutes, seconds) = (secs / 3600, secs / 60 % 60, secs % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn kind_of(kind: StreamKind) -> Option<TrackKind> {
    match kind {
        StreamKind::Audio => Some(TrackKind::Audio),
        StreamKind::Subtitles => Some(TrackKind::Subtitles),
        StreamKind::Video => None,
    }
}

fn pick(kind: TrackKind, choice: TrackChoice) -> StageIn {
    StageIn::Media(MediaIn::Select { kind, choice })
}

#[component]
fn Tracks(doc: Held<MediaDoc>, cx: StageCx) -> Element {
    let live = cx.media.read();
    let send = cx.send;
    let speeds: Vec<MenuItem<Speed>> = Speed::PRESETS
        .iter()
        .map(|speed| MenuItem::new(*speed, speed_text(*speed)))
        .collect();
    let current = live.speed;
    rsx! {
        div { class: "viewer-tracks",
            div { class: "viewer-tracks-speed",
                p { class: "viewer-tracks-heading", "Speed" }
                PopUpButton::<Speed> {
                    items: speeds,
                    value: Some(current),
                    common: Common {
                        aria_label: Some("Speed".to_owned()),
                        ..Common::default()
                    },
                    onpick: move |speed: Speed| send.call(StageIn::Media(MediaIn::SetSpeed(speed))),
                }
            }
            {track_list(&live, StreamKind::Audio, "Audio", send)}
            {track_list(&live, StreamKind::Subtitles, "Subtitles", send)}
        }
    }
}

/// One kind's heading and rows; subtitles have a row for none.
fn track_list(
    live: &MediaLive,
    kind: StreamKind,
    heading: &str,
    send: EventHandler<StageIn>,
) -> Element {
    let Some(which) = kind_of(kind) else {
        return rsx! {};
    };
    let tracks: Vec<&MediaTrack> = live.of_kind(kind).collect();
    if tracks.is_empty() {
        return rsx! {};
    }
    let none_playing = tracks.iter().all(|track| !track.playing);
    let offers_off = matches!(kind, StreamKind::Subtitles);
    rsx! {
        p { class: "viewer-tracks-heading", "{heading}" }
        if offers_off {
            Row {
                title: "Off",
                state: RowState { selection: none_playing, ..RowState::default() },
                onclick: move |_| send.call(pick(which, TrackChoice::Off)),
            }
        }
        for track in tracks {
            {
                let (id, playing) = (track.id, track.playing);
                rsx! {
                    Row {
                        key: "{which:?}-{id}",
                        title: track.name(),
                        state: RowState { selection: playing, ..RowState::default() },
                        onclick: move |_| send.call(pick(which, TrackChoice::Track(id))),
                    }
                }
            }
        }
    }
}

#[component]
fn Chapters(doc: Held<MediaDoc>, cx: StageCx) -> Element {
    let live = cx.media.read();
    let send = cx.send;
    if live.chapters.is_empty() {
        return rsx! { p { class: "viewer-tracks-heading", "This recording has no chapters." } };
    }
    let now = live.position.and_then(|position| live.chapter_at(position));
    rsx! {
        div { class: "viewer-chapters", role: "list",
            for (at, chapter) in live.chapters.iter().enumerate() {
                {
                    let index = u32::try_from(at).unwrap_or(u32::MAX);
                    let title = if chapter.title.is_empty() {
                        format!("Chapter {}", at + 1)
                    } else {
                        chapter.title.clone()
                    };
                    let state = RowState { selection: now == Some(at), ..RowState::default() };
                    rsx! {
                        Row {
                            key: "{at}",
                            title,
                            state,
                            onclick: move |_| send.call(StageIn::Media(MediaIn::GoToChapter(index))),
                            detail: Some(clock_text(chapter.start).into()),
                        }
                    }
                }
            }
        }
    }
}

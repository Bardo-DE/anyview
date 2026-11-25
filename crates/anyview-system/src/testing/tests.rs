use super::*;
use crate::media::{MediaControl, MediaSession, MediaState, PlaybackStatus};
use crate::stacking::{Stacking, StackingOutcome, WindowStacking};

#[tokio::test]
async fn the_media_fake_records_states_and_delivers_pressed_controls() {
    let mut fake = FakeMediaSession::new();
    let mut state = MediaState::stopped();
    state.status = PlaybackStatus::Playing;
    fake.publish(&state).await.unwrap();
    fake.press(MediaControl::Next);
    assert_eq!(fake.published(), vec![state]);
    assert_eq!(fake.next_control().await, Some(MediaControl::Next));
}

#[test]
fn the_stacking_fake_refuses_keep_above_only_when_unsupported() {
    const CASES: &[(&str, StackingSupport, Stacking, StackingOutcome)] = &[
        (
            "supported",
            StackingSupport::Supported,
            Stacking::KeepAbove,
            StackingOutcome::Applied,
        ),
        (
            "unsupported",
            StackingSupport::Unsupported,
            Stacking::KeepAbove,
            StackingOutcome::Unsupported,
        ),
        (
            "normal is always applied",
            StackingSupport::Unsupported,
            Stacking::Normal,
            StackingOutcome::Applied,
        ),
    ];
    for (name, support, asked, want) in CASES {
        let fake = FakeStacking::with(*support);
        assert_eq!(fake.request(*asked), *want, "{name}");
        assert_eq!(fake.requested(), vec![*asked], "{name}");
    }
}

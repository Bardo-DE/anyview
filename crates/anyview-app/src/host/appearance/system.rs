//! What the system prefers (scheme, reduced motion, contrast, accent colour), as `mundy` hears
//! it: from the desktop's settings portal on Linux, AppKit on macOS and the Windows settings.

use futures_util::{Stream, StreamExt as _};
use mundy::{AccentColor, ColorScheme, Interest, Preferences, PreferencesStream, ReducedMotion};
use std::time::Duration;
use ui_components::prelude::{Accent, Scheme, SystemSettings};
use ui_components::style::appearance::system::Contrast;

/// The longest the windows wait to open with the system's look rather than the defaults. The
/// system is followed all the same, so a later answer still arrives.
const PATIENCE: Duration = Duration::from_millis(300);

/// Where the windows hear what the system prefers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    /// The system, followed as it changes.
    Followed,
    /// These preferences, whatever the system says: a test's.
    Fixed(SystemSettings),
}

/// What the system prefers, in the UI kit's words.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Preferred {
    pub(super) system: SystemSettings,
    pub(super) accent: Accent,
}

impl System {
    /// The preferences now, and the stream of later ones when the system is followed. On macOS
    /// the stream must be made on the main thread, so that is where this is to be polled.
    pub(super) async fn open(self) -> (Preferred, Option<PreferencesStream>) {
        match self {
            System::Fixed(system) => (
                Preferred {
                    system,
                    ..Preferred::default()
                },
                None,
            ),
            System::Followed => {
                let asked = Interest::ColorScheme
                    | Interest::ReducedMotion
                    | Interest::Contrast
                    | Interest::AccentColor;
                first(Preferences::stream(asked)).await
            }
        }
    }
}

/// The first answer of `said`, or the defaults when it takes longer than `PATIENCE`; with the
/// stream to follow, unless it has ended.
async fn first<S>(mut said: S) -> (Preferred, Option<S>)
where
    S: Stream<Item = Preferences> + Unpin,
{
    match tokio::time::timeout(PATIENCE, said.next()).await {
        Ok(Some(first)) => (preferred(first), Some(said)),
        Ok(None) => (Preferred::default(), None),
        Err(_elapsed) => {
            log::debug!("the system has not said its look yet");
            (Preferred::default(), Some(said))
        }
    }
}

/// `said` in the UI kit's words.
pub(super) fn preferred(said: Preferences) -> Preferred {
    let system = SystemSettings::default()
        .with_scheme(match said.color_scheme {
            ColorScheme::Dark => Scheme::Dark,
            ColorScheme::Light | ColorScheme::NoPreference => Scheme::Light,
        })
        .with_reduced_motion(said.reduced_motion == ReducedMotion::Reduce)
        .with_contrast(match said.contrast {
            mundy::Contrast::More => Contrast::High,
            mundy::Contrast::NoPreference | mundy::Contrast::Less | mundy::Contrast::Custom => {
                Contrast::Normal
            }
        });
    Preferred {
        system,
        accent: accent(said.accent_color),
    }
}

/// The kit's accent nearest in hue to the system's colour: graphite for a grey, the default when
/// the system names none.
fn accent(said: AccentColor) -> Accent {
    // The hues of the accents as desktops draw them, in degrees.
    const HUES: [(Accent, f64); 7] = [
        (Accent::Red, 357.0),
        (Accent::Orange, 25.0),
        (Accent::Yellow, 45.0),
        (Accent::Green, 125.0),
        (Accent::Blue, 212.0),
        (Accent::Purple, 290.0),
        (Accent::Pink, 335.0),
    ];
    let Some(colour) = said.0 else {
        return Accent::default();
    };
    let [red, green, blue, _] = colour.to_f64_array();
    let most = red.max(green).max(blue);
    let spread = most - red.min(green).min(blue);
    if spread < 0.18 {
        return Accent::Graphite;
    }
    let sixth = if most == red {
        (green - blue) / spread
    } else if most == green {
        (blue - red) / spread + 2.0
    } else {
        (red - green) / spread + 4.0
    };
    let hue = (sixth * 60.0).rem_euclid(360.0);
    let apart = |other: f64| (hue - other).abs().min(360.0 - (hue - other).abs());
    HUES.iter()
        .min_by(|a, b| apart(a.1).total_cmp(&apart(b.1)))
        .map_or_else(Accent::default, |nearest| nearest.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only "more" contrast is more, and a system that says nothing has the first run's look.
    #[test]
    fn what_the_system_prefers_is_the_kit_s_look() {
        assert_eq!(preferred(Preferences::default()), Preferred::default());
        let mut said = Preferences::default();
        said.color_scheme = ColorScheme::Dark;
        said.reduced_motion = ReducedMotion::Reduce;
        said.contrast = mundy::Contrast::More;
        assert_eq!(
            preferred(said).system,
            SystemSettings::default()
                .with_scheme(Scheme::Dark)
                .with_reduced_motion(true)
                .with_contrast(Contrast::High)
        );
        for other in [mundy::Contrast::Less, mundy::Contrast::Custom] {
            said.contrast = other;
            let look = preferred(said).system;
            assert_eq!(look, look.with_contrast(Contrast::Normal), "{other:?}");
        }
    }

    #[test]
    fn the_system_s_accent_is_the_kit_s_nearest() {
        for (rgb, kit) in [
            (0x0000_7AFF_u32, Accent::Blue),
            (0x0035_84E4, Accent::Blue),
            (0x00A5_50A7, Accent::Purple),
            (0x00F7_4F9E, Accent::Pink),
            (0x00FF_5257, Accent::Red),
            (0x00E6_2D42, Accent::Red),
            (0x00F7_821B, Accent::Orange),
            (0x00FF_C600, Accent::Yellow),
            (0x0062_BA46, Accent::Green),
            (0x008C_8C8C, Accent::Graphite),
        ] {
            let [_, red, green, blue] = rgb.to_be_bytes();
            let mut said = Preferences::default();
            said.accent_color =
                AccentColor(Some(mundy::Srgba::from_u8_array([red, green, blue, 255])));
            assert_eq!(preferred(said).accent, kit, "{rgb:06x}");
        }
    }

    /// A portal that answers late opens the windows with the defaults and is still heard.
    #[tokio::test]
    async fn a_late_answer_is_still_followed() {
        let (send, mut answers) = tokio::sync::mpsc::unbounded_channel();
        let said = futures_util::stream::poll_fn(move |context| answers.poll_recv(context));
        let (at_start, followed) = first(said).await;
        assert_eq!(at_start, Preferred::default());
        let mut followed = followed.expect("the stream is kept");
        let mut late = Preferences::default();
        late.color_scheme = ColorScheme::Dark;
        send.send(late).expect("the stream is listening");
        assert_eq!(followed.next().await, Some(late));
    }
}

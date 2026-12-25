//! What the system prefers (scheme, reduced motion, contrast), as `mundy` hears it: from the
//! desktop's settings portal on Linux, AppKit on macOS and the Windows settings.

use futures_util::StreamExt as _;
use mundy::{ColorScheme, Interest, Preferences, PreferencesStream, ReducedMotion};
use std::time::Duration;
use ui_components::prelude::{Scheme, SystemSettings};
use ui_components::style::appearance::system::Contrast;

/// The longest the system is waited for before the windows open: a stuck desktop portal answers
/// nothing.
const PATIENCE: Duration = Duration::from_secs(5);

/// Where the windows hear what the system prefers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    /// The system, followed as it changes.
    Followed,
    /// These preferences, whatever the system says: a test's.
    Fixed(SystemSettings),
}

impl System {
    /// The preferences now, and the stream of later ones when the system is followed. On macOS
    /// the stream must be made on the main thread, so that is where this is to be polled.
    pub(super) async fn open(self) -> (SystemSettings, Option<PreferencesStream>) {
        match self {
            System::Fixed(settings) => (settings, None),
            System::Followed => {
                let asked = Interest::ColorScheme | Interest::ReducedMotion | Interest::Contrast;
                let mut said = Preferences::stream(asked);
                match tokio::time::timeout(PATIENCE, said.next()).await {
                    Ok(Some(first)) => (system_settings(first), Some(said)),
                    Ok(None) => (SystemSettings::default(), None),
                    Err(_elapsed) => {
                        log::debug!("the system did not say its look in time");
                        (SystemSettings::default(), None)
                    }
                }
            }
        }
    }
}

/// `said` in the UI kit's words.
pub(super) fn system_settings(said: Preferences) -> SystemSettings {
    SystemSettings::default()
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
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only "more" contrast is more, and a system that says nothing has the first run's look.
    #[test]
    fn what_the_system_prefers_is_the_kit_s_look() {
        assert_eq!(
            system_settings(Preferences::default()),
            SystemSettings::default()
        );
        let mut said = Preferences::default();
        said.color_scheme = ColorScheme::Dark;
        said.reduced_motion = ReducedMotion::Reduce;
        said.contrast = mundy::Contrast::More;
        assert_eq!(
            system_settings(said),
            SystemSettings::default()
                .with_scheme(Scheme::Dark)
                .with_reduced_motion(true)
                .with_contrast(Contrast::High)
        );
        for other in [mundy::Contrast::Less, mundy::Contrast::Custom] {
            said.contrast = other;
            let look = system_settings(said);
            assert_eq!(look, look.with_contrast(Contrast::Normal), "{other:?}");
        }
    }
}

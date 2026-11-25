//! The desktop's now-playing entry, when the desktop has one to give.

#[cfg(all(feature = "desktop", target_os = "linux"))]
use anyview_system::linux::MprisSession;
use anyview_system::{MediaControl, MediaSession, MediaState};
use anyview_system::{SystemEnv, SystemError};

/// The program's one now-playing entry: MPRIS on the session bus (`desktop`), or nothing
/// when there is no bus or this build has no desktop services (the players still play; the
/// desktop just cannot see them).
#[derive(Debug)]
pub enum NowPlaying {
    /// The viewer as an MPRIS player.
    #[cfg(all(feature = "desktop", target_os = "linux"))]
    Mpris(MprisSession),
    /// No entry: publishing is nothing, and no control ever arrives.
    Absent,
}

impl NowPlaying {
    /// Claim the player's name on `env`'s session bus; with no bus the entry is absent, and the
    /// reason is said once. A build without `desktop` has no entry and says nothing.
    #[cfg(all(feature = "desktop", target_os = "linux"))]
    pub async fn register(env: &SystemEnv) -> NowPlaying {
        match MprisSession::register(env).await {
            Ok(session) => NowPlaying::Mpris(session),
            Err(error) => {
                log::warn!("no now-playing entry for the desktop: {error}");
                NowPlaying::Absent
            }
        }
    }

    /// This build has no desktop services: no entry.
    #[cfg(not(all(feature = "desktop", target_os = "linux")))]
    pub async fn register(_env: &SystemEnv) -> NowPlaying {
        NowPlaying::Absent
    }
}

impl MediaSession for NowPlaying {
    async fn publish(&self, state: &MediaState) -> Result<(), SystemError> {
        match self {
            #[cfg(all(feature = "desktop", target_os = "linux"))]
            NowPlaying::Mpris(session) => session.publish(state).await,
            NowPlaying::Absent => {
                let _ = state;
                Ok(())
            }
        }
    }

    async fn next_control(&mut self) -> Option<MediaControl> {
        match self {
            #[cfg(all(feature = "desktop", target_os = "linux"))]
            NowPlaying::Mpris(session) => session.next_control().await,
            NowPlaying::Absent => std::future::pending().await,
        }
    }
}

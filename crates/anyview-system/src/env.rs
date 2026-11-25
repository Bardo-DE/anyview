//! What the viewer's own services reach outside the process, beside what the shared platform edge
//! (`anyview_platform::Env`) names: how a program is started, the audio driver the person asked
//! for, the folders programs are found in, and the screen windows are fitted to. Chosen once by
//! the binary; no implementation reads the environment itself.

use crate::spawn::{ProcessSpawn, RefuseSpawn, Spawn};
use anyview_platform::{BusRoute, Dirs, Env};
use std::ffi::OsString;
use std::ops::Deref;
use std::path::Path;
use std::sync::Arc;

/// The platform edge's [`Env`] and the seams the viewer adds to it. It reads as an `Env`
/// (`system.dirs`, `&system` where an `&Env` is taken); start from [`SystemEnv::from_process`] or
/// [`SystemEnv::isolated`] and change a seam with a `with_*` method.
#[derive(Debug, Clone)]
pub struct SystemEnv {
    /// The person's directories and the session bus.
    pub env: Env,
    /// How a program is started.
    pub spawn: Arc<dyn Spawn>,
    /// The audio driver the person asked for (`ANYVIEW_AUDIO_OUTPUT`), as they wrote it: the
    /// player parses it, and without one it lets the system's sound server choose.
    pub audio_output: Option<String>,
    /// `PATH`: the folders programs are found in, as the system wrote it.
    pub tool_path: OsString,
    /// The screen to fit windows to in place of the desktop's (`ANYVIEW_WINDOW_SCREEN`), as they
    /// wrote it: `WIDTHxHEIGHT` logical pixels, parsed by the window. For tests.
    pub window_screen: Option<String>,
}

impl Deref for SystemEnv {
    type Target = Env;

    fn deref(&self) -> &Env {
        &self.env
    }
}

impl SystemEnv {
    /// The process's own directories, session bus and child processes.
    #[must_use]
    pub fn from_process() -> SystemEnv {
        SystemEnv {
            env: Env::from_process(),
            spawn: Arc::new(ProcessSpawn),
            audio_output: std::env::var("ANYVIEW_AUDIO_OUTPUT")
                .ok()
                .filter(|text| !text.is_empty()),
            tool_path: std::env::var_os("PATH").unwrap_or_default(),
            window_screen: std::env::var("ANYVIEW_WINDOW_SCREEN")
                .ok()
                .filter(|text| !text.is_empty()),
        }
    }

    /// Nothing outside `scratch`: every directory inside it, no bus, and no program ever
    /// started. For tests that must never reach the person's session or files.
    #[must_use]
    pub fn isolated(scratch: &Path) -> SystemEnv {
        SystemEnv {
            env: Env::isolated(scratch),
            spawn: Arc::new(RefuseSpawn),
            audio_output: None,
            tool_path: OsString::new(),
            window_screen: None,
        }
    }

    /// The same environment with the person's directories `dirs`.
    #[must_use]
    pub fn with_dirs(self, dirs: Dirs) -> SystemEnv {
        SystemEnv {
            env: self.env.with_dirs(dirs),
            ..self
        }
    }

    /// The same environment reaching the session bus by `session`.
    #[must_use]
    pub fn with_session(self, session: BusRoute) -> SystemEnv {
        SystemEnv {
            env: self.env.with_session(session),
            ..self
        }
    }

    /// The same environment starting programs with `spawn`.
    #[must_use]
    pub fn with_spawn(self, spawn: Arc<dyn Spawn>) -> SystemEnv {
        SystemEnv { spawn, ..self }
    }

    /// The same environment finding programs in the folders of `tool_path`.
    #[must_use]
    pub fn with_tool_path(self, tool_path: OsString) -> SystemEnv {
        SystemEnv { tool_path, ..self }
    }

    /// The same environment fitting windows to the screen `window_screen` names.
    #[must_use]
    pub fn with_window_screen(self, window_screen: Option<String>) -> SystemEnv {
        SystemEnv {
            window_screen,
            ..self
        }
    }

    /// The same environment with the audio driver the person asked for, as they wrote it.
    #[must_use]
    pub fn with_audio_output(self, audio_output: Option<String>) -> SystemEnv {
        SystemEnv {
            audio_output,
            ..self
        }
    }
}

#[cfg(all(feature = "desktop", target_os = "linux"))]
impl SystemEnv {
    /// A connection builder for the session bus, or [`SystemError`](crate::SystemError) (no bus)
    /// when the route is [`BusRoute::Absent`].
    pub(crate) fn session_builder(
        &self,
    ) -> Result<zbus::connection::Builder<'static>, crate::SystemError> {
        match &self.env.session {
            BusRoute::Usual => zbus::connection::Builder::session(),
            BusRoute::Address(address) => zbus::connection::Builder::address(address.as_str()),
            BusRoute::Absent => return Err(crate::SystemError::no_bus()),
        }
        .map_err(|error| crate::SystemError::bus("connect to the session bus", error))
    }
}

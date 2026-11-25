//! The one error the viewer's own system services return. What the shared platform edge can fail
//! at (no bus, a bus call, the disk) is `anyview_platform::PlatformError`, carried whole; the rest
//! is what starting a program and talking to a plugin add.

use anyview_platform::PlatformError;
use anyview_plugin_protocol::{Capability, ErrorCode};
use std::time::Duration;

/// Why a system call failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SystemError {
    /// The shared platform edge failed: no bus, a bus call, the disk.
    #[error(transparent)]
    Platform(#[from] PlatformError),
    /// A program could not be started.
    #[error("cannot start {program:?}: {kind}")]
    Spawn {
        /// The program as named.
        program: String,
        /// What the operating system reported.
        kind: std::io::ErrorKind,
    },
    /// A plugin sent nothing for too long and was killed.
    #[error("the plugin {plugin} was silent for {waited:?}")]
    PluginSilent {
        /// The plugin's id.
        plugin: String,
        /// How long the host waited.
        waited: Duration,
    },
    /// A plugin ended without answering: it crashed, was killed, or exited early.
    #[error("the plugin {plugin} ended without an answer ({status})")]
    PluginCrashed {
        /// The plugin's id.
        plugin: String,
        /// How it ended, with the last line it wrote to stderr when it wrote one.
        status: String,
    },
    /// A plugin broke the protocol: bytes that are not a message, a message out of turn, a
    /// picture of the wrong size.
    #[error("the plugin {plugin} broke the protocol: {reason}")]
    PluginProtocol {
        /// The plugin's id.
        plugin: String,
        /// What was wrong.
        reason: String,
    },
    /// A plugin speaks a version of the protocol this viewer does not.
    #[error("the plugin {plugin} speaks protocol {offered}, this viewer speaks {supported}")]
    PluginVersion {
        /// The plugin's id.
        plugin: String,
        /// What it said in its `Hello`.
        offered: u32,
        /// What the viewer speaks.
        supported: u32,
    },
    /// A plugin's `Hello` does not list the capability that was asked of it.
    #[error("the plugin {plugin} does not answer {capability:?}")]
    PluginLacks {
        /// The plugin's id.
        plugin: String,
        /// What was asked.
        capability: Capability,
    },
    /// A plugin answered with an error of its own.
    #[error("the plugin {plugin} failed ({code:?}): {message}")]
    PluginFailed {
        /// The plugin's id.
        plugin: String,
        /// What a caller can act on.
        code: ErrorCode,
        /// What a person can read.
        message: String,
    },
    /// An export was cancelled and the plugin stopped (or was killed after the grace period).
    #[error("the plugin {plugin} was stopped")]
    PluginCancelled {
        /// The plugin's id.
        plugin: String,
    },
}

impl SystemError {
    /// A failed bus call named `call`.
    pub(crate) fn bus(call: &'static str, error: impl std::fmt::Display) -> Self {
        SystemError::Platform(PlatformError::Bus {
            call,
            reason: error.to_string(),
        })
    }

    /// The session bus is not there.
    #[cfg_attr(not(all(feature = "desktop", target_os = "linux")), allow(dead_code))]
    pub(crate) fn no_bus() -> Self {
        SystemError::Platform(PlatformError::NoBus)
    }
}

#[cfg(unix)]
impl From<plugin_host::run::RunError<Capability>> for SystemError {
    fn from(error: plugin_host::run::RunError<Capability>) -> Self {
        use plugin_host::run::RunError;
        match error {
            RunError::Spawn { program, kind } => SystemError::Spawn { program, kind },
            RunError::Silent { plugin, waited } => SystemError::PluginSilent {
                plugin: plugin.to_string(),
                waited,
            },
            RunError::Crashed { plugin, status } => SystemError::PluginCrashed {
                plugin: plugin.to_string(),
                status,
            },
            RunError::Protocol { plugin, reason } => SystemError::PluginProtocol {
                plugin: plugin.to_string(),
                reason,
            },
            RunError::Version {
                plugin,
                offered,
                supported,
            } => SystemError::PluginVersion {
                plugin: plugin.to_string(),
                offered,
                supported,
            },
            RunError::Lacks { plugin, capability } => SystemError::PluginLacks {
                plugin: plugin.to_string(),
                capability,
            },
            RunError::Cancelled { plugin } => SystemError::PluginCancelled {
                plugin: plugin.to_string(),
            },
        }
    }
}

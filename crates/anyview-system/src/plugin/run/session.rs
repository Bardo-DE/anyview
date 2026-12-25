//! One open request to one plugin.

use super::error::RunError;
use super::process::{Arrival, Process};
use crate::plugin::timeouts::Timeouts;
use anyview_plugin::PluginId;
use anyview_plugin_protocol::Frame;
use anyview_plugin_protocol::{HostMessage, PluginMessage};
use std::fmt;
use std::ops::ControlFlow;
use std::time::Instant;

/// How often a stream looks at its cancel check while the plugin is quiet.
const CANCEL_POLL: std::time::Duration = std::time::Duration::from_millis(50);

/// A plugin that has greeted, been checked, and been sent its request. Dropping the session
/// kills the plugin and everything it started, and reaps it, on every path out.
pub(in crate::plugin) struct Session {
    process: Process,
    timeouts: Timeouts,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("plugin", &self.process.id())
            .field("timeouts", &self.timeouts)
            .finish_non_exhaustive()
    }
}

impl Session {
    pub(super) fn new(process: Process, timeouts: Timeouts) -> Session {
        Session { process, timeouts }
    }

    /// The plugin's id.
    #[must_use]
    pub(in crate::plugin) fn id(&self) -> &PluginId {
        self.process.id()
    }

    /// The plugin broke the protocol for `reason`: an answer of the wrong shape, a picture that
    /// does not match its header.
    pub(in crate::plugin) fn broke(&self, reason: impl Into<String>) -> RunError {
        RunError::broke(self.id(), reason)
    }

    /// The one message that answers a request that has no stream. Waits at most the silence
    /// timeout.
    ///
    /// # Errors
    ///
    /// Returns [`RunError`] when the plugin could not be run or its answer could not be read.
    pub(in crate::plugin) fn reply(&mut self) -> Result<Frame<PluginMessage>, RunError> {
        match self.process.receive(self.timeouts.silence)? {
            Arrival::Message(frame) => Ok(frame),
            Arrival::Quiet => Err(RunError::Silent {
                plugin: self.id().clone(),
                waited: self.timeouts.silence,
            }),
        }
    }

    /// Reads messages until `on_message` breaks with a value. Each message starts the silence
    /// wait again. When `cancel` first answers yes, `cancel_request` is sent and the plugin has
    /// the cancel grace to stop; after that it is killed and the result is
    /// [`RunError::Cancelled`] (unless the plugin finished first).
    ///
    /// `on_message` gets the plugin's id and the message, and says whether to go on. An error of
    /// its own ends the stream, and the plugin with it.
    ///
    /// # Errors
    ///
    /// Returns `E`: the error `on_message` ended the stream with, or the [`RunError`] converted
    /// into `E` when the plugin is silent, is cancelled, or its output cannot be read.
    pub(in crate::plugin) fn stream<T, E>(
        &mut self,
        mut cancel: impl FnMut(Instant) -> bool,
        cancel_request: &HostMessage,
        mut on_message: impl FnMut(&PluginId, Frame<PluginMessage>) -> Result<ControlFlow<T>, E>,
    ) -> Result<T, E>
    where
        E: From<RunError>,
    {
        let mut asked_to_cancel: Option<Instant> = None;
        let mut quiet_since = Instant::now();
        loop {
            let now = Instant::now();
            if let Some(since) = asked_to_cancel {
                if now.duration_since(since) >= self.timeouts.cancel_grace {
                    return Err(RunError::Cancelled {
                        plugin: self.id().clone(),
                    }
                    .into());
                }
            } else if cancel(now) {
                self.process.send(cancel_request)?;
                asked_to_cancel = Some(now);
            }
            if now.duration_since(quiet_since) >= self.timeouts.silence {
                return Err(RunError::Silent {
                    plugin: self.id().clone(),
                    waited: self.timeouts.silence,
                }
                .into());
            }
            match self.process.receive(CANCEL_POLL)? {
                Arrival::Quiet => {}
                Arrival::Message(frame) => {
                    quiet_since = Instant::now();
                    if let ControlFlow::Break(done) = on_message(self.process.id(), frame)? {
                        return Ok(done);
                    }
                }
            }
        }
    }
}

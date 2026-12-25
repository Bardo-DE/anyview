//! What a host's handler can do while it serves the request, and how the plugin ends.

use super::fault::Fault;
use anyview_plugin_protocol::{WireError, write_frame};
use serde::Serialize;
use std::io::Write;
use std::sync::mpsc::Receiver;

/// How the plugin's run ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ending {
    /// The plugin is done and exits cleanly.
    Finished,
    /// The plugin never greeted and stays silent.
    Mute,
    /// The plugin stays alive and says nothing more.
    Hung,
    /// The plugin dies with `code` after writing `said` to stderr.
    Crashed {
        /// The exit status.
        code: u8,
        /// The line written to stderr before dying; empty for none.
        said: String,
    },
}

/// The plugin's side of one conversation, handed to the host's closure with the request.
#[derive(Debug)]
pub struct Conversation<'a, W, Q> {
    pub(super) out: &'a mut W,
    pub(super) inbox: &'a Receiver<Q>,
    pub(super) is_cancel: fn(&Q) -> bool,
    pub(super) fault: Option<Fault>,
}

impl<W: Write, Q> Conversation<'_, W, Q> {
    /// Writes one message and its payload as a frame.
    pub fn say<T: Serialize>(&mut self, message: &T, payload: &[u8]) -> Result<(), WireError> {
        write_frame(self.out, message, payload)
    }

    /// Writes `bytes` as they are, for a host's own kind of broken frame.
    pub fn say_raw(&mut self, bytes: &[u8]) -> Result<(), WireError> {
        self.out
            .write_all(bytes)
            .and_then(|()| self.out.flush())
            .map_err(|error| WireError::Io { kind: error.kind() })
    }

    /// Whether the host has asked to cancel since the last call, taking everything it has sent
    /// meanwhile off the queue. Under [`Fault::IgnoreCancel`] the answer is always no.
    pub fn cancelled(&mut self) -> bool {
        let mut asked = false;
        while let Ok(request) = self.inbox.try_recv() {
            asked |= (self.is_cancel)(&request);
        }
        asked && self.fault != Some(Fault::IgnoreCancel)
    }
}

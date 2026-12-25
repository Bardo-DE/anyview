//! Starting a plugin for a request.

use super::error::RunError;
use super::process::{Arrival, Log, Process};
use super::session::Session;
use crate::plugin::timeouts::Timeouts;
use anyview_plugin::Installed;
use anyview_plugin_protocol::Frame;
use anyview_plugin_protocol::{Capability, HostMessage, PROTOCOL_VERSION, PluginMessage};
use std::sync::Arc;

/// Runs requests against plugins. A request starts the plugin, takes its greeting, checks it and
/// sends the request; the [`Session`] it returns kills the process on every path out.
#[derive(Debug, Clone)]
pub(in crate::plugin) struct Runner {
    log: Log,
    timeouts: Timeouts,
}

impl Runner {
    /// A runner which waits as `timeouts` say. The plugin's stderr lines go to standard error as
    /// `anyview: plugin <id>: <line>`.
    #[must_use]
    pub(in crate::plugin) fn new(timeouts: Timeouts) -> Runner {
        Runner {
            log: Log {
                app: "anyview",
                sink: Arc::new(|line| eprintln!("{line}")),
            },
            timeouts,
        }
    }

    /// What `plugin` says of itself when started: its greeting message, checked against the
    /// protocol the host speaks. Blocking: it starts the plugin and kills it.
    ///
    /// # Errors
    ///
    /// Returns [`RunError`] when the plugin could not be run or its answer could not be read.
    pub(in crate::plugin) fn hello(
        &self,
        plugin: &Installed,
    ) -> Result<Frame<PluginMessage>, RunError> {
        let mut process = self.start(plugin)?;
        self.greeting(&mut process)
    }

    /// Starts `plugin`, takes its greeting, checks that it answers `capability`, and sends
    /// `request`. No reply may carry more than `payload_limit` bytes of payload.
    ///
    ///
    /// # Errors
    ///
    /// Returns [`RunError`] when the plugin could not be run or its answer could not be read.
    pub(in crate::plugin) fn open(
        &self,
        plugin: &Installed,
        capability: Capability,
        request: &HostMessage,
        payload_limit: u64,
    ) -> Result<Session, RunError> {
        let mut process = self.start(plugin)?;
        let hello = self.greeting(&mut process)?;
        let answers = matches!(
            &hello.message,
            PluginMessage::Hello(hello) if hello.provides.contains(&capability)
        );
        if !answers {
            return Err(RunError::Lacks {
                plugin: process.id().clone(),
                capability,
            });
        }
        process.limit_payload(payload_limit);
        process.send(request)?;
        Ok(Session::new(process, self.timeouts))
    }

    fn start(&self, plugin: &Installed) -> Result<Process, RunError> {
        Process::spawn(
            &plugin.manifest.id,
            plugin.manifest.program.as_ref(),
            self.log.clone(),
        )
    }

    /// The plugin's first message, checked against the protocol this host speaks.
    fn greeting(&self, process: &mut Process) -> Result<Frame<PluginMessage>, RunError> {
        let frame = match process.receive(self.timeouts.hello)? {
            Arrival::Message(frame) => frame,
            Arrival::Quiet => {
                return Err(RunError::Silent {
                    plugin: process.id().clone(),
                    waited: self.timeouts.hello,
                });
            }
        };
        let PluginMessage::Hello(greeting) = &frame.message else {
            return Err(RunError::unexpected(process.id(), &frame.message));
        };
        if greeting.protocol != PROTOCOL_VERSION {
            return Err(RunError::Version {
                plugin: process.id().clone(),
                offered: greeting.protocol,
                supported: PROTOCOL_VERSION,
            });
        }
        Ok(frame)
    }
}

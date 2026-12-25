//! Asking a plugin where none can be started (Windows: `run` is Unix's). The runner
//! has the requests of the Unix one and each answers that the plugin could not be started, so
//! the viewer shows what it has without the plugin.

use super::timeouts::Timeouts;
use crate::error::SystemError;
use anyview_core::work::Stop;
use anyview_core::{FilePath, PixelArea, PixelLen};
use anyview_platform::ThumbPixels;
use anyview_plugin::Installed;
use anyview_plugin_protocol::{Done, ExportRequest, FactRow, Hello, Progress};

/// Runs requests against plugins. Here none can be started.
#[derive(Debug, Clone, Default)]
pub struct PluginRunner {
    _timeouts: Timeouts,
}

impl PluginRunner {
    /// A runner that waits as `timeouts` say.
    #[must_use]
    pub fn new(timeouts: Timeouts) -> PluginRunner {
        PluginRunner {
            _timeouts: timeouts,
        }
    }

    /// What `plugin` says of itself when started: it cannot be started here.
    pub fn hello(&self, plugin: &Installed) -> Result<Hello, SystemError> {
        Err(self.cannot_start(plugin))
    }

    /// The rows of facts `plugin` reads from `path`.
    pub fn probe(&self, plugin: &Installed, _path: &FilePath) -> Result<Vec<FactRow>, SystemError> {
        Err(self.cannot_start(plugin))
    }

    /// A picture of `path` no larger than `max_edge` on its longer side.
    pub fn thumbnail(
        &self,
        plugin: &Installed,
        _path: &FilePath,
        _max_edge: PixelLen,
    ) -> Result<ThumbPixels, SystemError> {
        Err(self.cannot_start(plugin))
    }

    /// A picture of `path` with at most `max_area` pixels.
    pub fn decode(
        &self,
        plugin: &Installed,
        _path: &FilePath,
        _max_area: PixelArea,
    ) -> Result<ThumbPixels, SystemError> {
        Err(self.cannot_start(plugin))
    }

    /// Runs an export.
    pub fn export(
        &self,
        plugin: &Installed,
        _request: &ExportRequest,
        _stop: &Stop,
        _on_progress: impl FnMut(Progress),
    ) -> Result<Done, SystemError> {
        Err(self.cannot_start(plugin))
    }

    fn cannot_start(&self, plugin: &Installed) -> SystemError {
        SystemError::Spawn {
            program: plugin.manifest.id.as_str().to_owned(),
            kind: std::io::ErrorKind::Unsupported,
        }
    }
}

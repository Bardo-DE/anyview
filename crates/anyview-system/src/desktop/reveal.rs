//! Showing a file in the file manager through `org.freedesktop.FileManager1.ShowItems`.

use crate::env::SystemEnv;
use crate::error::SystemError;
use crate::reveal::Reveal;
use anyview_core::FilePath;
use anyview_platform::file_uri;

const FILE_MANAGER: &str = "org.freedesktop.FileManager1";
const FILE_MANAGER_PATH: &str = "/org/freedesktop/FileManager1";
/// No startup notification id: the window is not launched from a click the manager could
/// attribute.
const NO_STARTUP_ID: &str = "";

/// [`Reveal`] through the file manager's own bus name.
#[derive(Debug, Clone)]
pub struct FileManagerReveal {
    env: SystemEnv,
}

impl FileManagerReveal {
    /// A reveal on `env`'s session bus.
    pub fn new(env: SystemEnv) -> Self {
        FileManagerReveal { env }
    }
}

impl Reveal for FileManagerReveal {
    async fn reveal(&self, file: &FilePath) -> Result<(), SystemError> {
        let connection = self
            .env
            .session_builder()?
            .build()
            .await
            .map_err(|error| SystemError::bus("connect to the session bus", error))?;
        connection
            .call_method(
                Some(FILE_MANAGER),
                FILE_MANAGER_PATH,
                Some(FILE_MANAGER),
                "ShowItems",
                &(vec![file_uri(file)], NO_STARTUP_ID),
            )
            .await
            .map(drop)
            .map_err(|error| SystemError::bus("show the file in the file manager", error))
    }
}

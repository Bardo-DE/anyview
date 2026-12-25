//! The session bus of a [`SystemEnv`].

use crate::SystemError;
use crate::env::SystemEnv;
use anyview_platform::BusRoute;

impl SystemEnv {
    /// A connection builder for the session bus, or [`SystemError`] (no bus)
    /// when the route is [`BusRoute::Absent`].
    pub(crate) fn session_builder(
        &self,
    ) -> Result<zbus::connection::Builder<'static>, SystemError> {
        match &self.env.session {
            BusRoute::Usual => zbus::connection::Builder::session(),
            BusRoute::Address(address) => zbus::connection::Builder::address(address.as_str()),
            BusRoute::Absent => return Err(SystemError::no_bus()),
        }
        .map_err(|error| SystemError::bus("connect to the session bus", error))
    }
}

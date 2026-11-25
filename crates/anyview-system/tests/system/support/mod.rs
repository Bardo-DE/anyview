//! What the tests of this crate share: an environment on a private session bus.

// Each test file uses some of these helpers, so an unused one is not dead code.
#![allow(dead_code)]

use anyview_platform::BusRoute;
use anyview_system::SystemEnv;
use base_testkit::PrivateBus;

/// An environment whose session bus is `bus` and whose directories are scratch.
pub fn env_of(bus: &PrivateBus) -> SystemEnv {
    SystemEnv::isolated(bus.scratch()).with_session(BusRoute::Address(bus.address().to_owned()))
}

//! The integration tests of anyview-platform, in one binary so they link once.

#![allow(
    clippy::unwrap_used,
    reason = "a test that cannot unwrap its fixture has already failed"
)]

mod single_instance;
mod socket_instance;
#[cfg(feature = "desktop")]
mod support;

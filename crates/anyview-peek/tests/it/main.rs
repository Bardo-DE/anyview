//! The integration tests of anyview-peek, in one binary so they link once.

#![allow(
    clippy::unwrap_used,
    reason = "a test that cannot unwrap its fixture has already failed"
)]

mod book;
mod deadline;
mod frames;
mod injected;
mod isolation;
mod location_privacy;
mod media;
mod natural;
mod no_media;
mod office;
mod pane;
mod parts;
mod peek;
mod picture_gpu;
mod probe;
mod support;
mod worker;

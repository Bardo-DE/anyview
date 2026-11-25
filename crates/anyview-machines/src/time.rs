//! Durations from settings, added to the stamps machines are given.

use std::time::Duration;
use ui_core::time::stamp::Stamp;

/// `at` plus `span`, saturating, in the whole milliseconds a [`Stamp`] counts.
pub(crate) fn after(at: Stamp, span: Duration) -> Stamp {
    at.after_span(span)
}

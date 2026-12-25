//! Durations from settings, added to the stamps machines are given.

use base_machine::time::stamp::Stamp;
use std::time::Duration;

/// `at` plus `span`, saturating, in the whole milliseconds a [`Stamp`] counts.
pub(crate) fn after(at: Stamp, span: Duration) -> Stamp {
    at.after_span(span)
}

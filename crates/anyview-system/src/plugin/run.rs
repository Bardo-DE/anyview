//! Running a plugin: start its program, take its greeting, send one request, read the answer
//! with a deadline, and kill it and everything it started on every path out.
//!
//! A crash, a hang or a lie of a plugin is an event and costs one request: it is a [`RunError`],
//! never a panic and never a stuck thread. Reading polls the pipe, so no thread of its own is
//! needed. Unix only (process groups, `poll`).

mod error;
mod process;
mod runner;
mod session;

pub(crate) use error::RunError;
pub(super) use runner::Runner;
pub(super) use session::Session;

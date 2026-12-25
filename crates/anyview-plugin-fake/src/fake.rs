//! The plugin's half of a conversation: it greets, hands the request to a closure, and
//! misbehaves in one of the ways of [`Fault`] when asked to.

mod conversation;
mod fault;
mod plugin;

pub use conversation::{Conversation, Ending};
pub use fault::{Fault, fault_argument};
pub use plugin::Fake;

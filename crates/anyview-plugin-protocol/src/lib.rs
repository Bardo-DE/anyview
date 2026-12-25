//! The plugin protocol, version 1 (ARCHITECTURE section 2l): what a viewer and a plugin say to
//! each other, and how a message is framed on a pipe (`read_frame` and `write_frame` for a
//! plugin's main loop, `FrameDecoder` for the host). The crate has no I/O of its own and depends
//! on `serde`, `serde_json` and `thiserror` only, so a plugin written in Rust depends on this
//! crate and nothing else of the viewer's.
//!
//! A plugin greets the host, and the host reads the greeting back as the same message:
//!
//! ```
//! use anyview_plugin_protocol::{
//!     Capability, Hello, PROTOCOL_VERSION, PluginMessage, WireError, read_frame, write_frame,
//! };
//!
//! let hello = PluginMessage::Hello(Hello {
//!     protocol: PROTOCOL_VERSION,
//!     name: "demo".to_owned(),
//!     provides: vec![Capability::Probe],
//!     targets: Vec::new(),
//! });
//! let mut pipe = Vec::new();
//! write_frame(&mut pipe, &hello, &[])?;
//! let frame = read_frame::<_, PluginMessage>(&mut pipe.as_slice())?;
//! assert_eq!(frame.message, hello);
//! assert!(frame.payload.is_empty());
//! # Ok::<(), WireError>(())
//! ```

#![warn(missing_docs)]

mod capability;
mod error;
mod message;
mod wire;

pub use capability::Capability;
pub use error::ImageSizeError;
pub use message::{
    DecodeRequest, Done, ErrorCode, ExportRequest, FactRow, FactsReply, Failure, Hello,
    HostMessage, ImageHeader, MicroRange, PROTOCOL_VERSION, PluginMessage, ProbeRequest, Progress,
    ThumbnailRequest,
};
pub use wire::{
    Frame, FrameDecoder, MAX_JSON_BYTES, MAX_PAYLOAD_BYTES, WireError, encode_frame, read_frame,
    write_frame,
};

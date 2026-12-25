//! Looks into any file: what it is, and something to draw for it.
//!
//! A [`View`] is opened on a file or on bytes, says its [`Kind`] and its [`Fact`]s, and gives its
//! [`Page`]s one at a time. A page is a shape to draw (a picture, lines of text, a table), never a
//! format, so a program that draws every shape draws every file.
//!
//! ```no_run
//! use anyview::{Page, Size, View};
//!
//! let mut view = View::open("photo.jpg")?;
//! match view.page(0, Size::new(800, 600))? {
//!     Page::Image(image) => println!("{:?}", image.size()),
//!     Page::Text(text) => println!("{}", text.as_str()),
//!     _ => println!("a shape this program does not draw"),
//! }
//! # Ok::<(), anyview::Error>(())
//! ```
//!
//! Files are not trusted. Every call stays inside limits on the bytes read, the pixels decoded and
//! the time spent, set by [`Options`] and safe when left alone. Every call blocks: a program with a
//! window runs them on a thread of its own.
//!
//! A [`Text`] may say what its parts are (the syntax of source code, the headings and emphasis of
//! Markdown) as [`Span`]s. They name no colour: a program picks those for the look it is in.
//!
//! High-range pictures (OpenEXR, Radiance HDR) are tone mapped to what a screen shows: each linear
//! channel goes through the extended Reinhard curve, whose white is the brightest value of the
//! picture as drawn and never below 1, and is then encoded as sRGB.
//!
//! Each family of formats is a Cargo feature.

#[cfg(not(any(
    feature = "archive",
    feature = "font",
    feature = "image",
    feature = "pdf",
    feature = "text"
)))]
compile_error!("anyview reads nothing with no format enabled: turn on one or more");

mod error;
mod fact;
mod format;
mod kind;
mod meter;
mod options;
mod page;
mod view;

pub use error::{Error, ErrorKind};
pub use fact::Fact;
pub use kind::Kind;
pub use options::Options;
pub use page::{Entry, Image, List, Node, Page, Role, Size, Span, Table, Text, Tree};
pub use view::View;

/// The result of looking into a file.
pub type Result<T> = std::result::Result<T, Error>;

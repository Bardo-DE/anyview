//! Data whose values lie inside each other: JSON, and JSON Lines, which is one value after another.

use super::text::Plain;
use super::{Format, Ready, Unopened};
use crate::meter::Meter;
use crate::{ErrorKind, Fact, Kind, Node, Page, Result, Tree};
use serde::de::{DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use std::fmt;
use std::io::{BufReader, Read};

/// The most values that are given.
const NODES: usize = 2_000;

/// The most that are given of those directly inside one value. All are counted.
const INSIDE: usize = 100;

/// The most characters of a name or a value that are given.
const LONG: usize = 200;

/// The mark some programs start a text with.
const MARK: &[u8] = "\u{FEFF}".as_bytes();

/// What data is named. Only that tells it from a text with braces.
const NAMES: &[&str] = &[
    "json",
    "jsonl",
    "ndjson",
    "geojson",
    "ipynb",
    "webmanifest",
    "har",
];

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    _: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    if !file.is_named(NAMES) || !Plain::claims(file.head) {
        return Ok(None);
    }
    let tree = read(file.head, meter)?;
    Ok(tree.map(|tree| -> Box<dyn Format> {
        Box::new(Ready {
            kind: Kind::Tree,
            page: Page::Tree(tree),
        })
    }))
}

/// Reads the values, or nothing when it does not read as data and is only text.
fn read(head: &[u8], meter: &mut Meter) -> Result<Option<Tree>> {
    let mut source = BufReader::new(&mut *meter);
    if head.starts_with(MARK) {
        source
            .read_exact(&mut [0; MARK.len()])
            .map_err(|why| crate::Error::new(ErrorKind::Io, why))?;
    }
    let mut json = serde_json::Deserializer::from_reader(source);
    let mut found = Found::default();
    while json.end().is_err() {
        if found.nodes.len() >= NODES {
            found.cut = true;
            break;
        }
        let value = Value {
            found: &mut found,
            depth: 0,
            key: None,
        };
        if let Err(why) = value.deserialize(&mut json) {
            drop(json);
            let why = meter.blame(crate::Error::new(ErrorKind::Damaged, why));
            // Stopped by a limit, what was read stands. Otherwise it is no data at all.
            if why.kind() == ErrorKind::Damaged {
                return Ok(None);
            }
            if found.nodes.is_empty() {
                return Err(why);
            }
            found.cut = true;
            break;
        }
    }
    Ok((!found.nodes.is_empty()).then(|| Tree::new(found.nodes, !found.cut)))
}

/// The values so far.
#[derive(Default)]
struct Found {
    nodes: Vec<Node>,
    cut: bool,
}

/// One value, to be read and added to what was found.
struct Value<'a> {
    found: &'a mut Found,
    depth: usize,
    key: Option<String>,
}

impl Value<'_> {
    fn add(self, value: String) {
        self.found
            .nodes
            .push(Node::new(self.depth, self.key, value, None));
    }

    /// Adds a value that holds others and those that `next` reads into it, one at a time, until it
    /// says there are no more.
    fn add_all<E>(
        self,
        value: &str,
        mut next: impl FnMut(Option<Value<'_>>) -> std::result::Result<bool, E>,
    ) -> std::result::Result<(), E> {
        let at = self.found.nodes.len();
        let node = |key, count| Node::new(self.depth, key, value.to_owned(), Some(count));
        self.found.nodes.push(node(self.key.clone(), 0));
        for count in 0.. {
            let room = count < INSIDE && self.found.nodes.len() < NODES;
            let inside = room.then(|| Value {
                found: &mut *self.found,
                depth: self.depth + 1,
                key: None,
            });
            if !next(inside)? {
                break;
            }
            self.found.cut |= !room;
            // Said as it goes: a limit may stop it at any point.
            self.found.nodes[at] = node(self.key.clone(), count + 1);
        }
        Ok(())
    }
}

impl<'de> DeserializeSeed<'de> for Value<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> std::result::Result<(), D::Error> {
        from.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Value<'_> {
    type Value = ();

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a value")
    }

    fn visit_unit<E: Error>(self) -> std::result::Result<(), E> {
        self.add("null".to_owned());
        Ok(())
    }

    fn visit_bool<E: Error>(self, value: bool) -> std::result::Result<(), E> {
        self.add(value.to_string());
        Ok(())
    }

    fn visit_u64<E: Error>(self, value: u64) -> std::result::Result<(), E> {
        self.add(value.to_string());
        Ok(())
    }

    fn visit_i64<E: Error>(self, value: i64) -> std::result::Result<(), E> {
        self.add(value.to_string());
        Ok(())
    }

    fn visit_f64<E: Error>(self, value: f64) -> std::result::Result<(), E> {
        self.add(value.to_string());
        Ok(())
    }

    fn visit_str<E: Error>(self, value: &str) -> std::result::Result<(), E> {
        self.add(serde_json::Value::from(short(value)).to_string());
        Ok(())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> std::result::Result<(), A::Error> {
        self.add_all("[]", |inside| {
            Ok(match inside {
                Some(value) => items.next_element_seed(value)?.is_some(),
                None => items.next_element::<IgnoredAny>()?.is_some(),
            })
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut items: A) -> std::result::Result<(), A::Error> {
        self.add_all("{}", |inside| {
            let Some(mut value) = inside else {
                return Ok(items.next_entry::<IgnoredAny, IgnoredAny>()?.is_some());
            };
            let Some(key) = items.next_key::<String>()? else {
                return Ok(false);
            };
            value.key = Some(short(&key));
            items.next_value_seed(value)?;
            Ok(true)
        })
    }
}

/// `text`, or its start and `…`.
fn short(text: &str) -> String {
    match text.char_indices().nth(LONG) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

//! The syntax of source code, marked by `syntect` with the syntaxes `two-face` carries.

use crate::{Role, Span};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::LazyLock;
use std::time::Instant;
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference, SyntaxSet};

/// Read once, when the first text is opened.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// The most of a text that is marked; what follows is plain.
const MOST: usize = 256 << 10;

/// A longer line is left plain: minified code makes the regex engine crawl.
const LINE: usize = 4 << 10;

/// The syntax a file's first line names, such as `#!/bin/sh`.
pub(super) fn of_first_line(head: &[u8]) -> Option<&'static SyntaxReference> {
    let line = head.split(|byte| *byte == b'\n').next()?;
    let line = String::from_utf8_lossy(&line[..line.len().min(256)]);
    SYNTAXES.find_syntax_by_first_line(&line).filter(is_code)
}

/// The syntax of a file called `name`, by the whole name (`Makefile`) or its extension.
pub(super) fn of_name(name: &str) -> Option<&'static SyntaxReference> {
    let extension = || name.rsplit_once('.').map(|(_, extension)| extension);
    SYNTAXES
        .find_syntax_by_extension(name)
        .or_else(|| SYNTAXES.find_syntax_by_extension(extension()?))
        .filter(is_code)
}

/// The syntax a fenced block's label names: a language or an extension.
#[cfg(feature = "markdown")]
pub(super) fn of_label(label: &str) -> Option<&'static SyntaxReference> {
    SYNTAXES.find_syntax_by_token(label).filter(is_code)
}

fn is_code(syntax: &&SyntaxReference) -> bool {
    syntax.name != "Plain Text"
}

/// The spans of `text` read as `syntax`, as far as there is time until `deadline`.
pub(super) fn spans(syntax: &SyntaxReference, text: &str, deadline: Instant) -> Vec<Span> {
    // A grammar that breaks on a text leaves it plain: the words are still all there.
    catch_unwind(AssertUnwindSafe(|| parse(syntax, text, deadline))).unwrap_or_default()
}

fn parse(syntax: &SyntaxReference, text: &str, deadline: Instant) -> Vec<Span> {
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut known = HashMap::new();
    let mut spans = Vec::new();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        if start >= MOST || Instant::now() >= deadline {
            break;
        }
        if line.len() <= LINE {
            // What the grammar cannot follow is plain from there on.
            let Ok(ops) = state.parse_line(line, &SYNTAXES) else {
                break;
            };
            let mut at = 0;
            for (index, op) in ops {
                let index = index.min(line.len());
                if index > at && line.is_char_boundary(index) {
                    push(
                        &mut spans,
                        start + at..start + index,
                        style(&stack, &mut known),
                    );
                    at = index;
                }
                if stack.apply(&op).is_err() {
                    return spans;
                }
            }
            if at < line.len() {
                let rest = start + at..start + line.len();
                push(&mut spans, rest, style(&stack, &mut known));
            }
        }
        start += line.len();
    }
    spans
}

/// How a scope is shown.
#[derive(Debug, Clone, Copy, Default)]
struct Style {
    role: Role,
    strong: bool,
    emphasis: bool,
}

/// Scope and its style, most specific first. An entry holds for the scope and those under it.
const RULES: &[(&str, Role)] = &[
    ("comment", Role::Comment),
    ("punctuation.definition.comment", Role::Comment),
    ("punctuation.definition.string", Role::String),
    ("punctuation.definition.tag", Role::Tag),
    ("punctuation.definition.annotation", Role::Attribute),
    ("punctuation", Role::Punctuation),
    ("string", Role::String),
    ("constant.character.escape", Role::Escape),
    ("constant.numeric", Role::Number),
    ("constant", Role::Constant),
    ("support.constant", Role::Constant),
    ("keyword.operator", Role::Operator),
    ("keyword", Role::Keyword),
    ("storage", Role::Keyword),
    ("entity.name.function", Role::Function),
    ("support.function", Role::Function),
    ("variable.function", Role::Function),
    ("entity.name.tag", Role::Tag),
    ("entity.other.attribute-name", Role::Attribute),
    ("variable.annotation", Role::Attribute),
    ("entity.name.type", Role::Type),
    ("entity.name.class", Role::Type),
    ("entity.name.struct", Role::Type),
    ("entity.name.enum", Role::Type),
    ("entity.name.trait", Role::Type),
    ("entity.name.interface", Role::Type),
    ("entity.other.inherited-class", Role::Type),
    ("support.type", Role::Type),
    ("support.class", Role::Type),
    ("variable", Role::Variable),
    ("markup.heading", Role::Heading),
    ("markup.inserted", Role::Inserted),
    ("markup.deleted", Role::Deleted),
    ("markup.raw", Role::String),
    ("markup.quote", Role::Quote),
];

/// The style of the innermost scope on `stack` that has one. What each scope maps to is kept in
/// `known`, because building a scope's name allocates.
fn style(stack: &ScopeStack, known: &mut HashMap<Scope, Option<Style>>) -> Style {
    stack
        .as_slice()
        .iter()
        .rev()
        .find_map(|scope| {
            *known
                .entry(*scope)
                .or_insert_with(|| style_of(&scope.build_string()))
        })
        // No scope with a style is plain words.
        .unwrap_or_default()
}

fn style_of(scope: &str) -> Option<Style> {
    let is_under = |prefix: &str| {
        scope
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    };
    let plain = Style::default();
    if is_under("markup.bold") {
        return Some(Style {
            strong: true,
            ..plain
        });
    }
    if is_under("markup.italic") {
        return Some(Style {
            emphasis: true,
            ..plain
        });
    }
    RULES
        .iter()
        .find(|(prefix, _)| is_under(prefix))
        .map(|&(_, role)| Style {
            role,
            strong: role == Role::Heading,
            ..plain
        })
}

/// Adds the span over `range`, joined to the one before when they look alike.
fn push(spans: &mut Vec<Span>, range: std::ops::Range<usize>, style: Style) {
    let Style {
        role,
        strong,
        emphasis,
    } = style;
    if role == Role::Plain && !strong && !emphasis {
        return;
    }
    match spans.last_mut() {
        Some(last)
            if last.end == range.start
                && (last.role, last.strong, last.emphasis) == (role, strong, emphasis) =>
        {
            last.end = range.end;
        }
        _ => spans.push(Span {
            start: range.start,
            end: range.end,
            role,
            strong,
            emphasis,
            ..Span::default()
        }),
    }
}

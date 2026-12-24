//! Finding, shared by the PDF, text, table and tree stages: the hits themselves live with whoever
//! searched (a document can have thousands), so a stage holds only which one is current and how
//! many there are, and asks for the others to be shown.

use crate::typed::TypedText;
use std::num::NonZeroU32;

/// How many hits a search found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct HitCount(pub u32);

/// Which hit, from 0 in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct HitIndex(pub u32);

/// Which way to step through the hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitStep {
    /// Towards the end of the document, wrapping to the first.
    Next,
    /// Towards the start, wrapping to the last.
    Previous,
}

/// Where a search stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindHits {
    /// The find bar is open with nothing typed, so there is nothing to search for.
    Idle,
    /// The search has been asked for and has not answered.
    Pending,
    /// It answered with nothing.
    NoMatch,
    /// It found hits, and one is current.
    Found(HitCursor),
}

/// The current hit among a non-zero number of hits. It cannot point past the last one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitCursor {
    current: u32,
    count: NonZeroU32,
}

impl FindHits {
    /// What a search's answer means: `count` hits, the one nearest where the person is first.
    #[must_use]
    pub const fn answered(count: HitCount, nearest: HitIndex) -> FindHits {
        match NonZeroU32::new(count.0) {
            Some(count) => FindHits::Found(HitCursor {
                current: nearest.0 % count.get(),
                count,
            }),
            None => FindHits::NoMatch,
        }
    }

    /// Where a search stands the moment `query` is asked for: nothing typed has nothing to
    /// wait for.
    #[must_use]
    pub fn asked(query: &TypedText) -> FindHits {
        if query.is_empty() {
            FindHits::Idle
        } else {
            FindHits::Pending
        }
    }

    /// The hits after stepping; the other states have nowhere to go and stay as they are.
    #[must_use]
    pub fn stepped(self, step: HitStep) -> FindHits {
        match self {
            FindHits::Found(cursor) => FindHits::Found(cursor.stepped(step)),
            FindHits::Idle | FindHits::Pending | FindHits::NoMatch => self,
        }
    }

    /// The hits after making `hit` the current one (past the last it wraps); the other states
    /// have no hit to go to and stay as they are.
    #[must_use]
    pub fn jumped(self, hit: HitIndex) -> FindHits {
        match self {
            FindHits::Found(cursor) => FindHits::Found(HitCursor {
                current: hit.0 % cursor.count,
                ..cursor
            }),
            FindHits::Idle | FindHits::Pending | FindHits::NoMatch => self,
        }
    }

    /// How many hits there are, when the search found some.
    #[must_use]
    pub fn count(self) -> Option<HitCount> {
        match self {
            FindHits::Found(cursor) => Some(HitCount(cursor.count.get())),
            FindHits::Idle | FindHits::Pending | FindHits::NoMatch => None,
        }
    }

    /// The current hit, when there is one.
    #[must_use]
    pub fn current(self) -> Option<HitIndex> {
        match self {
            FindHits::Found(cursor) => Some(HitIndex(cursor.current)),
            FindHits::Idle | FindHits::Pending | FindHits::NoMatch => None,
        }
    }
}

impl HitCursor {
    fn stepped(self, step: HitStep) -> HitCursor {
        let count = self.count.get();
        let current = match step {
            HitStep::Next => (self.current + 1) % count,
            HitStep::Previous => (self.current + count - 1) % count,
        };
        HitCursor { current, ..self }
    }
}

impl FindOut {
    /// What asking for `query` calls for: a search, or clearing the marks when nothing is typed.
    #[must_use]
    pub fn asked(query: &TypedText) -> FindOut {
        if query.is_empty() {
            FindOut::Clear
        } else {
            FindOut::Search(query.clone())
        }
    }
}

/// The find a stage has up beside its reading (a table's, a tree's, a text's while it is edited):
/// its text, and where its search stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageFind {
    /// What is searched for.
    pub query: TypedText,
    /// Where the search stands.
    pub hits: FindHits,
}

impl StageFind {
    /// The find that has just been asked for `query`: its search has not answered.
    #[must_use]
    pub fn asked(query: TypedText) -> StageFind {
        let hits = FindHits::asked(&query);
        StageFind { query, hits }
    }
}

/// What a find wants done, for any stage that finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindOut {
    /// Search the document for this text and answer with the hit count.
    Search(TypedText),
    /// Show this hit: scroll to it and mark it.
    ShowHit(HitIndex),
    /// Take the hit marks away.
    Clear,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_that_found_hits_knows_how_many() {
        // name, where the search stands, hits counted
        const CASES: &[(&str, FindHits, u32)] = &[
            ("nothing typed", FindHits::Idle, 0),
            ("waiting", FindHits::Pending, 0),
            ("nothing found", FindHits::NoMatch, 0),
            (
                "three found",
                FindHits::answered(HitCount(3), HitIndex(1)),
                3,
            ),
            ("one found", FindHits::answered(HitCount(1), HitIndex(0)), 1),
        ];
        for (name, hits, want) in CASES {
            assert_eq!(hits.count().map_or(0, |count| count.0), *want, "{name}");
        }
    }

    #[test]
    fn a_jump_lands_on_the_hit_and_wraps_past_the_last() {
        let hits = FindHits::answered(HitCount(3), HitIndex(0));
        assert_eq!(hits.jumped(HitIndex(2)).current(), Some(HitIndex(2)));
        assert_eq!(hits.jumped(HitIndex(4)).current(), Some(HitIndex(1)));
        assert_eq!(FindHits::Pending.jumped(HitIndex(1)), FindHits::Pending);
        assert_eq!(FindHits::NoMatch.jumped(HitIndex(1)), FindHits::NoMatch);
    }
}

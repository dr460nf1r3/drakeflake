//! Bare `u64`s mix at every boundary (a console session passed where a load
//! generation belongs compiles). The field is private, so only a counter makes a new value.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

macro_rules! counter {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u64);

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        #[cfg(test)]
        impl From<u64> for $name {
            fn from(value: u64) -> Self {
                Self(value)
            }
        }
    };
}

counter!(
    LoadGeneration,
    "One load of one target: stale results carry an older one."
);
counter!(
    HomeEpoch,
    "Home Manager user selections: answers for a previous user are dropped."
);
counter!(
    ConsoleSession,
    "One program run's block of console rows: redraws of an older run are dropped."
);
counter!(
    ReloadNumber,
    "One reload after a write: an older reload must not post after a newer one."
);
counter!(
    SearchNumber,
    "One source search: hits of an older query are dropped."
);
counter!(
    TreeNumber,
    "One option tree build of a view: an older build is dropped."
);

/// Hands out counter values shared between threads.
pub struct Sequence(AtomicU64);

impl Sequence {
    #[must_use = "the sequence is only built"]
    pub const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    // Relaxed: the counter guards no other data and one atomic is always read coherently.
    fn advance(&self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed).wrapping_add(1)
    }

    fn last(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

impl Default for Sequence {
    fn default() -> Self {
        Self::new()
    }
}

impl LoadGeneration {
    #[must_use = "the next counter value is the only result"]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl HomeEpoch {
    #[must_use = "the next counter value is the only result"]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl ReloadNumber {
    #[must_use = "the next counter value is the only result"]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl TreeNumber {
    #[must_use = "the next counter value is the only result"]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

impl ConsoleSession {
    pub fn issue(sequence: &Sequence) -> Self {
        Self(sequence.advance())
    }
}

impl SearchNumber {
    pub fn issue(sequence: &Sequence) -> Self {
        Self(sequence.advance())
    }

    pub fn is_latest(self, sequence: &Sequence) -> bool {
        sequence.last() == self.0
    }
}

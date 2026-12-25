//! Bare `u64`s mix at every boundary (a console session passed where a load
//! generation belongs compiles). The field is private, so only a counter makes a new value.

use core::fmt;
use core::sync::atomic::{AtomicU64, Ordering};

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
    ($name:ident, $doc:literal, next) => {
        counter!($name, $doc);

        impl $name {
            #[must_use = "the next counter value is the only result"]
            pub const fn next(self) -> Self {
                Self(self.0.wrapping_add(1))
            }
        }
    };
}

counter!(
    LoadGeneration,
    "One load of one target: stale results carry an older one.",
    next
);
counter!(
    TargetEpoch,
    "Changes of the flake or host: answers about a target that was left are dropped.",
    next
);
counter!(
    PlanNumber,
    "One request for a fix plan: the plan of an older request is dropped.",
    next
);
counter!(
    OutputEpoch,
    "Changes of the output file: an answer for an older one is dropped.",
    next
);
counter!(
    HomeEpoch,
    "Home Manager user selections: answers for a previous user are dropped.",
    next
);
counter!(
    ConsoleSession,
    "One program run's block of console rows: redraws of an older run are dropped."
);
counter!(
    ReloadNumber,
    "One reload after a write: an older reload must not post after a newer one.",
    next
);
counter!(
    SearchNumber,
    "One source search: hits of an older query are dropped."
);
counter!(
    OperationId,
    "One exclusive operation: only the running one may end the slot.",
    next
);
counter!(
    ActivityId,
    "One status bar activity: a guard removes only its own entry.",
    next
);
counter!(
    TreeNumber,
    "One option tree build of a view: an older build is dropped.",
    next
);

counter!(
    PreviewNumber,
    "One preview of an update: the answer of an older one is dropped.",
    next
);

counter!(
    CustomiseNumber,
    "One job of the page that customises a package: the answer of a stopped one is dropped.",
    next
);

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

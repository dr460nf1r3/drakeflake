use drakeflake_render::OptionName;

use crate::message::Place;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cause {
    UndefinedVariable {
        name: String,
        at: Option<Place>,
    },
    Syntax {
        message: String,
        at: Option<Place>,
    },
    MissingAttribute {
        name: String,
        /// The source reads it from `pkgs`, so it is the name of a package.
        in_packages: bool,
        at: Option<Place>,
    },
    UnknownOption {
        name: OptionName,
        files: Vec<String>,
    },
    WrongType {
        name: OptionName,
        expected: String,
        files: Vec<String>,
    },
    Conflict {
        name: OptionName,
        files: Vec<String>,
    },
    NoValue {
        name: OptionName,
    },
    Recursion {
        at: Option<Place>,
    },
    Assertion {
        failed: Vec<String>,
    },
    Refused {
        /// With the version, as in `vscode-1.150.0`.
        package: String,
        refusal: Refusal,
    },
    Broken {
        package: String,
    },
    HashMismatch {
        derivation: String,
        specified: String,
        got: String,
    },
    BuilderFailed {
        derivation: String,
        log: Vec<String>,
    },
    Collision {
        paths: Vec<String>,
    },
    DiskFull,
    Network {
        host: String,
        status: Option<u16>,
    },
    UnitsFailed {
        units: Vec<String>,
        scope: UnitScope,
    },
    Untracked {
        file: String,
    },
    Unknown {
        lines: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Holds the name of the licence.
    Unfree(String),
    /// Holds the known issues.
    Insecure(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitScope {
    System,
    User,
}

impl Cause {
    pub const KEYS: [&str; 19] = [
        "undefined-variable",
        "syntax",
        "missing-attribute",
        "unknown-option",
        "wrong-type",
        "conflict",
        "no-value",
        "recursion",
        "assertion",
        "refused",
        "broken",
        "hash-mismatch",
        "builder-failed",
        "collision",
        "disk-full",
        "network",
        "unit-failed",
        "untracked",
        "unknown",
    ];

    #[must_use = "only names the cause"]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::UndefinedVariable { name: _, at: _ } => "undefined-variable",
            Self::Syntax { message: _, at: _ } => "syntax",
            Self::MissingAttribute {
                name: _,
                in_packages: _,
                at: _,
            } => "missing-attribute",
            Self::UnknownOption { name: _, files: _ } => "unknown-option",
            Self::WrongType {
                name: _,
                expected: _,
                files: _,
            } => "wrong-type",
            Self::Conflict { name: _, files: _ } => "conflict",
            Self::NoValue { name: _ } => "no-value",
            Self::Recursion { at: _ } => "recursion",
            Self::Assertion { failed: _ } => "assertion",
            Self::Refused {
                package: _,
                refusal: _,
            } => "refused",
            Self::Broken { package: _ } => "broken",
            Self::HashMismatch {
                derivation: _,
                specified: _,
                got: _,
            } => "hash-mismatch",
            Self::BuilderFailed {
                derivation: _,
                log: _,
            } => "builder-failed",
            Self::Collision { paths: _ } => "collision",
            Self::DiskFull => "disk-full",
            Self::Network { host: _, status: _ } => "network",
            Self::UnitsFailed { units: _, scope: _ } => "unit-failed",
            Self::Untracked { file: _ } => "untracked",
            Self::Unknown { lines: _ } => "unknown",
        }
    }
}

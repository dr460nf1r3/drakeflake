use serde::Serialize;

use super::InputKind;

/// Whether flake.nix names a fixed revision for the input.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Pin {
    #[default]
    Floating,
    Fixed(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockedInput {
    pub name: String,
    pub kind: InputKind,
    pub source: String,
    pub reference: Option<String>,
    pub rev: Option<String>,
    pub last_modified: Option<i64>,
    pub web_url: Option<String>,
    pub commit_url: Option<String>,
    pub remote: Option<String>,
    pub locked_url: Option<String>,
    pub pin_base: Option<String>,
    pub pin: Pin,
    pub nested: Vec<NestedInput>,
}

/// The row the Inputs page reads, with `follows` and `pinned` as flat fields.
#[derive(Serialize)]
struct InputRow<'a> {
    name: &'a str,
    kind: &'a InputKind,
    source: &'a str,
    reference: Option<&'a str>,
    rev: Option<&'a str>,
    last_modified: Option<i64>,
    web_url: Option<&'a str>,
    commit_url: Option<&'a str>,
    pinned: bool,
    follows: Option<&'a str>,
    nested: &'a [NestedInput],
}

impl Serialize for LockedInput {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        InputRow {
            name: &self.name,
            kind: &self.kind,
            source: &self.source,
            reference: self.reference.as_deref(),
            rev: self.rev.as_deref(),
            last_modified: self.last_modified,
            web_url: self.web_url.as_deref(),
            commit_url: self.commit_url.as_deref(),
            pinned: matches!(self.pin, Pin::Fixed(_)),
            follows: self.kind.follows(),
            nested: &self.nested,
        }
        .serialize(serializer)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct NestedInput {
    pub name: String,
    pub follows: Option<String>,
    pub follows_root: bool,
    pub source: Option<String>,
    pub rev: Option<String>,
    pub last_modified: Option<i64>,
    pub same_as: Option<String>,
    pub could_follow: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum UpdateCheck {
    UpToDate,
    Available {
        rev: String,
        compare_url: Option<String>,
        /// Locking it needs no rate-limited GitHub API call and no channel cache (`tarball-ttl`).
        #[serde(skip)]
        lock_url: Option<String>,
    },
    NotCheckable {
        reason: &'static str,
    },
    Failed {
        error: String,
    },
    Cancelled,
}

#[must_use = "only checks the name"]
pub fn is_input_name(name: &str) -> bool {
    let mut chars = name.chars();

    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

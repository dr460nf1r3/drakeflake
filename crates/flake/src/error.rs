use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_exec::ExecError;
use drakeflake_render::HostName;
use drakeflake_request::RequestError;

use crate::command::summarize_error;
use crate::foreign::Misplaced;

/// The oldest `flake.lock` version that is read.
pub const LOCK_VERSION: u32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlakeProblem {
    Empty,
    HasFragment,
    /// It would be read as an option of `nix`.
    StartsWithDash,
    ControlCharacters,
    NotUtf8,
    /// Relative inputs would resolve against the evaluation directory.
    RelativePath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostProblem {
    Empty,
    Unsupported(String),
}

#[derive(Debug)]
pub enum LockError {
    Read { path: PathBuf, source: io::Error },
    NotJson(serde_json::Error),
    Malformed(serde_json::Error),
    Version(Option<u32>),
    MissingNode { input: String, node: String },
    NoNodes,
    NoRootNode,
    NotFoundUpstream(String),
    Request(RequestError),
}

#[derive(Debug)]
pub enum FlakeError {
    Exec(ExecError),
    InvalidFlake(FlakeProblem),
    InvalidHost(HostProblem),
    /// Holds the end of what Nix wrote, of which the message shows only the error.
    Nix(String),
    /// Missing on NixOS older than 25.05, e.g. `images`.
    MissingAttribute {
        attr: String,
        output: String,
    },
    UnexpectedOutput {
        what: String,
        source: serde_json::Error,
    },
    EncodeArgument(serde_json::Error),
    Lock(LockError),
    NoOutputPath,
    NoOptionsJson(String),
    NotPackageSet(String),
    GaveUp {
        skipped: usize,
    },
    HostNotDeclared {
        host: HostName,
        found: String,
    },
    NoHostsDeclared,
    SeveralHosts(String),
    ThreadCrashed(&'static str),
    UnfilledPlaceholder(String),
    Temporary(io::Error),
    /// Git does not track the file, or it changed after it was read.
    NotInSource(String),
    Misplaced(Misplaced),
    ManualBuilds {
        forced: Box<Self>,
        plain: Box<Self>,
    },
}

impl LockError {
    #[must_use = "only checks the variant"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Request(error) if error.is_cancelled())
    }
}

impl FlakeError {
    #[must_use = "only checks the variant"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Exec(error) if error.is_cancelled())
            || matches!(self, Self::Lock(error) if error.is_cancelled())
    }

    #[must_use = "only checks the variant"]
    pub const fn log_level(&self) -> log::Level {
        if self.is_cancelled() {
            log::Level::Debug
        } else {
            log::Level::Warn
        }
    }

    #[must_use = "only checks the variant"]
    pub const fn is_timeout(&self) -> bool {
        matches!(self, Self::Exec(error) if error.is_timeout())
    }

    /// What Nix wrote when it ran and failed. A cancel and a timeout have none.
    #[must_use = "only reads the variant"]
    pub fn output(&self) -> Option<&str> {
        if let Self::Nix(output) | Self::MissingAttribute { attr: _, output } = self {
            Some(output)
        } else if let Self::ManualBuilds { forced: _, plain } = self {
            plain.output()
        } else {
            None
        }
    }

    #[must_use = "only reads the variant"]
    pub fn missing_attribute(&self) -> Option<&str> {
        match self {
            Self::MissingAttribute { attr, output: _ } => Some(attr),
            Self::Exec(_)
            | Self::InvalidFlake(_)
            | Self::InvalidHost(_)
            | Self::Nix(_)
            | Self::UnexpectedOutput { what: _, source: _ }
            | Self::EncodeArgument(_)
            | Self::Lock(_)
            | Self::NoOutputPath
            | Self::NoOptionsJson(_)
            | Self::NotPackageSet(_)
            | Self::GaveUp { skipped: _ }
            | Self::HostNotDeclared { host: _, found: _ }
            | Self::NoHostsDeclared
            | Self::SeveralHosts(_)
            | Self::ThreadCrashed(_)
            | Self::UnfilledPlaceholder(_)
            | Self::Temporary(_)
            | Self::NotInSource(_)
            | Self::Misplaced(_)
            | Self::ManualBuilds {
                forced: _,
                plain: _,
            } => None,
        }
    }
}

impl fmt::Display for FlakeProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "No flake configured",
            Self::HasFragment => "The flake path must not contain '#'. Set the host separately",
            Self::StartsWithDash => "The flake path must not start with '-'",
            Self::ControlCharacters => "The flake path contains control characters",
            Self::NotUtf8 => "The flake path is not valid UTF-8",
            Self::RelativePath => "Local flake paths must be absolute, starting with '/' or '~/'",
        })
    }
}

impl fmt::Display for HostProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("No host selected"),
            Self::Unsupported(host) => write!(f, "Unsupported host name \"{host}\""),
        }
    }
}

impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => {
                write!(f, "Cannot read {}: {source}", path.display())
            }
            Self::NotJson(err) => write!(f, "flake.lock is not valid JSON: {err}"),
            Self::Malformed(err) => write!(f, "flake.lock is malformed: {err}"),
            Self::Version(Some(version)) => {
                write!(
                    f,
                    "flake.lock has version {version}, version {LOCK_VERSION} or newer is supported"
                )
            }
            Self::Version(None) => f.write_str("flake.lock has no version"),
            Self::MissingNode { input, node } => {
                write!(
                    f,
                    "flake.lock: input {input} points to the missing node {node}"
                )
            }
            Self::NoNodes => f.write_str("flake.lock has no nodes"),
            Self::NoRootNode => f.write_str("flake.lock has no root node"),
            Self::NotFoundUpstream(pattern) => write!(f, "{pattern} not found upstream"),
            Self::Request(RequestError::Run(err @ ExecError::Spawn { program, cause: _ })) => {
                write!(f, "{err} (is {program} installed?)")
            }
            Self::Request(err) => err.fmt(f),
        }
    }
}

impl fmt::Display for FlakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exec(err) => err.fmt(f),
            Self::InvalidFlake(problem) => problem.fmt(f),
            Self::InvalidHost(problem) => problem.fmt(f),
            Self::Nix(output) | Self::MissingAttribute { attr: _, output } => {
                f.write_str(&summarize_error(output))
            }
            Self::UnexpectedOutput { what, source } => {
                write!(f, "unexpected {what} output: {source}")
            }
            Self::EncodeArgument(source) => {
                write!(f, "cannot encode the evaluation argument: {source}")
            }
            Self::Lock(err) => err.fmt(f),
            Self::NoOutputPath => f.write_str("nix build printed no output path"),
            Self::NoOptionsJson(out) => write!(f, "{out} has no options.json"),
            Self::NotPackageSet(set) => write!(f, "\"{set}\" is not a package set name"),
            Self::GaveUp { skipped } => write!(
                f,
                "gave up after skipping {skipped} entries that fail to evaluate"
            ),
            Self::HostNotDeclared { host, found } => write!(
                f,
                "Host \"{host}\" is not declared in this flake (found: {found})"
            ),
            Self::NoHostsDeclared => {
                f.write_str("This flake declares no nixosConfigurations or darwinConfigurations")
            }
            Self::SeveralHosts(names) => {
                write!(
                    f,
                    "Several hosts are declared ({names}). Choose one in Settings"
                )
            }
            Self::ThreadCrashed(what) => write!(f, "{what} crashed"),
            Self::UnfilledPlaceholder(name) => {
                write!(f, "the evaluation expression has no value for {name}")
            }
            Self::Temporary(err) => write!(f, "Cannot create a temporary file: {err}"),
            Self::NotInSource(file) => write!(
                f,
                "Nix reads another version of {file}. Add the file to git, or check again if you edited it."
            ),
            Self::Misplaced(misplaced) => misplaced.fmt(f),
            Self::ManualBuilds { forced, plain } => write!(f, "{forced}\n{plain}"),
        }
    }
}

impl core::error::Error for LockError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Read { path: _, source } => Some(source),
            Self::NotJson(err) | Self::Malformed(err) => Some(err),
            Self::Request(err) => err.source(),
            Self::NoNodes
            | Self::NoRootNode
            | Self::Version(_)
            | Self::MissingNode { input: _, node: _ }
            | Self::NotFoundUpstream(_) => None,
        }
    }
}

impl core::error::Error for FlakeError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Exec(err) => err.source(),
            Self::UnexpectedOutput { what: _, source } | Self::EncodeArgument(source) => {
                Some(source)
            }
            Self::Lock(err) => err.source(),
            Self::Temporary(err) => Some(err),
            Self::InvalidFlake(_)
            | Self::InvalidHost(_)
            | Self::Nix(_)
            | Self::MissingAttribute { attr: _, output: _ }
            | Self::NoOutputPath
            | Self::NoOptionsJson(_)
            | Self::NotPackageSet(_)
            | Self::GaveUp { skipped: _ }
            | Self::HostNotDeclared { host: _, found: _ }
            | Self::NoHostsDeclared
            | Self::SeveralHosts(_)
            | Self::ThreadCrashed(_)
            | Self::UnfilledPlaceholder(_)
            | Self::NotInSource(_)
            | Self::Misplaced(_) => None,
            Self::ManualBuilds { forced: _, plain } => plain.source(),
        }
    }
}

impl From<ExecError> for FlakeError {
    fn from(error: ExecError) -> Self {
        Self::Exec(error)
    }
}

impl From<Misplaced> for FlakeError {
    fn from(misplaced: Misplaced) -> Self {
        Self::Misplaced(misplaced)
    }
}

impl From<LockError> for FlakeError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}

impl From<RequestError> for LockError {
    fn from(error: RequestError) -> Self {
        Self::Request(error)
    }
}

use core::time::Duration;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use super::lines::LineSink;
use super::stderr_tail;

#[derive(Debug, Clone)]
pub struct Invocation<'a> {
    pub(crate) program: OsString,
    pub(crate) args: Vec<OsString>,
    pub(crate) input: Option<&'a str>,
    pub(crate) cwd: Option<&'a Path>,
    pub(crate) timeout: Duration,
    pub(crate) failure: log::Level,
    pub(crate) summarize: fn(&str) -> String,
    pub(crate) max_output: Option<usize>,
    /// Set on top of the inherited environment.
    pub(crate) env: Vec<(OsString, OsString)>,
    pub(crate) stderr_lines: Option<LineSink>,
}

impl<'a> Invocation<'a> {
    #[must_use = "the invocation is only built"]
    pub fn new(
        program: impl AsRef<OsStr>,
        args: impl IntoIterator<Item = impl AsRef<OsStr>>,
        timeout: Duration,
    ) -> Self {
        Self {
            program: program.as_ref().to_owned(),
            args: args
                .into_iter()
                .map(|arg| arg.as_ref().to_owned())
                .collect(),
            input: None,
            cwd: None,
            timeout,
            failure: log::Level::Warn,
            summarize: stderr_tail,
            max_output: None,
            env: Vec::new(),
            stderr_lines: None,
        }
    }

    /// Hands each stderr line to `sink` while the program runs. The captured stderr stays complete.
    #[must_use = "the invocation is only built"]
    pub fn stderr_lines(mut self, sink: LineSink) -> Self {
        self.stderr_lines = Some(sink);
        self
    }

    #[must_use = "the invocation is only built"]
    pub const fn input(mut self, input: &'a str) -> Self {
        self.input = Some(input);
        self
    }

    #[must_use = "the invocation is only built"]
    pub const fn cwd(mut self, cwd: Option<&'a Path>) -> Self {
        self.cwd = cwd;
        self
    }

    #[must_use = "the invocation is only built"]
    pub const fn failure(mut self, failure: log::Level) -> Self {
        self.failure = failure;
        self
    }

    #[must_use = "the invocation is only built"]
    pub const fn summarize(mut self, summarize: fn(&str) -> String) -> Self {
        self.summarize = summarize;
        self
    }

    #[must_use = "the invocation is only built"]
    pub fn env(mut self, name: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> Self {
        self.env
            .push((name.as_ref().to_owned(), value.as_ref().to_owned()));
        self
    }

    /// Applies to stdout and stderr each.
    #[must_use = "the invocation is only built"]
    pub const fn max_output(mut self, bytes: usize) -> Self {
        self.max_output = Some(bytes);
        self
    }
}

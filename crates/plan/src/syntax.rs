use core::fmt;
use core::time::Duration;
use std::ffi::OsStr;
use std::io::{Read as _, Write as _};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Instant;

use log::{debug, warn};

pub const SYNTAX_CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// A small file parses in a few milliseconds, and a plan may hold a thousand of them.
const MIN_POLL: Duration = Duration::from_millis(1);
const MAX_POLL: Duration = Duration::from_millis(50);
/// A finished parser closes stderr at once. This only guards against a hang.
const PIPE_GRACE: Duration = Duration::from_secs(5);
pub const PARSER: &str = "nix-instantiate";

/// A root caller passes `At`, so it never searches its own `PATH` for the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parser {
    OnPath,
    At(PathBuf),
}

impl Parser {
    #[must_use = "only names the program"]
    pub fn program(&self) -> &OsStr {
        match self {
            Self::OnPath => OsStr::new(PARSER),
            Self::At(path) => path.as_os_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxRun {
    pub success: bool,
    pub stderr: String,
}

/// Generic over the runner's error, so the app keeps `ExecError` and a cancelled run stays recognisable.
#[derive(Debug)]
pub enum SyntaxError<E = SyntaxRunError> {
    Invalid(String),
    Run(E),
}

impl<E> fmt::Display for SyntaxError<E>
where
    E: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(message) => f.write_str(message),
            Self::Run(error) => error.fmt(f),
        }
    }
}

impl<E> core::error::Error for SyntaxError<E>
where
    E: core::error::Error + 'static,
{
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Invalid(_) => None,
            Self::Run(error) => Some(error),
        }
    }
}

#[derive(Debug)]
pub enum SyntaxRunError {
    Spawn {
        program: String,
        source: std::io::Error,
    },
    Wait {
        program: String,
        source: std::io::Error,
    },
    Timeout {
        program: String,
        after: Duration,
    },
}

impl fmt::Display for SyntaxRunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn { program, source } => write!(f, "cannot run {program}: {source}"),
            Self::Wait { program, source } => write!(f, "waiting for {program} failed: {source}"),
            Self::Timeout { program, after } => {
                write!(f, "{program} timed out after {}s", after.as_secs())
            }
        }
    }
}

impl core::error::Error for SyntaxRunError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Spawn { source, program: _ } | Self::Wait { source, program: _ } => Some(source),
            Self::Timeout {
                program: _,
                after: _,
            } => None,
        }
    }
}

/// The text goes over stdin, so no file with a guessable name is ever written.
pub fn check_syntax_with<E>(
    parser: &Parser,
    text: &str,
    run: impl FnOnce(&OsStr, &[&str], &str) -> Result<SyntaxRun, E>,
) -> Result<(), SyntaxError<E>> {
    let finished = run(parser.program(), &["--parse", "-"], text).map_err(SyntaxError::Run)?;

    if finished.success {
        Ok(())
    } else {
        let message = finished.stderr.trim();
        debug!("syntax check failed: {message}");
        Err(SyntaxError::Invalid(message.to_owned()))
    }
}

pub fn check_syntax(parser: &Parser, text: &str) -> Result<(), SyntaxError> {
    check_syntax_with(parser, text, |program, args, input| {
        run_with_timeout(program, args, input, SYNTAX_CHECK_TIMEOUT)
    })
}

fn run_with_timeout(
    executable: &OsStr,
    args: &[&str],
    input: &str,
    timeout: Duration,
) -> Result<SyntaxRun, SyntaxRunError> {
    let name = executable.to_string_lossy();
    let program: &str = &name;
    let mut child = Command::new(executable)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| SyntaxRunError::Spawn {
            program: program.to_owned(),
            source,
        })?;

    let (sender, receiver) = mpsc::channel();
    let pipe = child.stderr.take();

    // Read concurrently: a parser blocked on a full pipe would never exit.
    std::thread::spawn(move || {
        sender.send(read_stderr(pipe)).ok();
    });

    // Written from a thread as well: a parser that stops reading must not
    // block the timeout. Dropping the pipe at the end of the thread sends EOF.
    let feed = child.stdin.take();
    let text = input.to_owned();
    std::thread::spawn(move || {
        if let Some(mut writer) = feed
            && let Err(err) = writer.write_all(text.as_bytes())
        {
            warn!("cannot pass the text to {PARSER}: {err}");
        }
    });

    let started = Instant::now();
    let mut pauses = pauses();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(source) => {
                reap(&mut child, program);
                return Err(SyntaxRunError::Wait {
                    program: program.to_owned(),
                    source,
                });
            }
        }

        if started.elapsed() > timeout {
            reap(&mut child, program);
            return Err(SyntaxRunError::Timeout {
                program: program.to_owned(),
                after: timeout,
            });
        }

        std::thread::sleep(pauses.next().unwrap_or(MAX_POLL));
    };

    Ok(SyntaxRun {
        success: status.success(),
        stderr: receiver.recv_timeout(PIPE_GRACE).unwrap_or_else(|err| {
            warn!("no stderr from {program}: {err}");
            String::new()
        }),
    })
}

fn pauses() -> impl Iterator<Item = Duration> {
    core::iter::successors(Some(MIN_POLL), |pause| Some((*pause * 2).min(MAX_POLL)))
}

/// The run already failed, so a parser that cannot be stopped or reaped is only worth a log line.
fn reap(child: &mut Child, program: &str) {
    if let Err(err) = child.kill() {
        debug!("cannot stop {program}: {err}");
    }

    if let Err(err) = child.wait() {
        debug!("cannot reap {program}: {err}");
    }
}

fn read_stderr(pipe: Option<std::process::ChildStderr>) -> String {
    let mut buffer = Vec::new();

    if let Some(mut pipe) = pipe
        && let Err(err) = pipe.read_to_end(&mut buffer)
    {
        warn!("cannot read the stderr of {PARSER}: {err}");
    }

    String::from_utf8_lossy(&buffer).into_owned()
}

#[cfg(test)]
mod tests;

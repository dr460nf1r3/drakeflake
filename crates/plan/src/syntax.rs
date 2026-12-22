use std::fmt;
use std::io::Read as _;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use log::{debug, warn};

pub const SYNTAX_CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_millis(50);
/// A finished parser closes stderr at once. This only guards against a hang.
const PIPE_GRACE: Duration = Duration::from_secs(5);
const PARSER: &str = "nix-instantiate";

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

impl<E> std::error::Error for SyntaxError<E>
where
    E: std::error::Error + 'static,
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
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

impl std::error::Error for SyntaxRunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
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
    text: &str,
    run: impl FnOnce(&str, &[&str], &str) -> Result<SyntaxRun, E>,
) -> Result<(), SyntaxError<E>> {
    let finished = run(PARSER, &["--parse", "-"], text).map_err(SyntaxError::Run)?;

    if finished.success {
        Ok(())
    } else {
        let message = finished.stderr.trim();
        debug!("syntax check failed: {message}");
        Err(SyntaxError::Invalid(message.to_owned()))
    }
}

pub fn check_syntax(text: &str) -> Result<(), SyntaxError> {
    check_syntax_with(text, |program, args, input| {
        run_with_timeout(program, args, input, SYNTAX_CHECK_TIMEOUT)
    })
}

fn run_with_timeout(
    program: &str,
    args: &[&str],
    input: &str,
    timeout: Duration,
) -> Result<SyntaxRun, SyntaxRunError> {
    let mut child = Command::new(program)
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
            && let Err(err) = std::io::Write::write_all(&mut writer, text.as_bytes())
        {
            warn!("cannot pass the text to {PARSER}: {err}");
        }
    });

    let started = Instant::now();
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

        std::thread::sleep(POLL_INTERVAL);
    };

    Ok(SyntaxRun {
        success: status.success(),
        stderr: receiver.recv_timeout(PIPE_GRACE).unwrap_or_else(|err| {
            warn!("no stderr from {program}: {err}");
            String::new()
        }),
    })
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

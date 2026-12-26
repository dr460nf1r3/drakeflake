mod group;
mod invocation;
mod lines;
mod pipe;
mod redact;

use core::time::Duration;
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::io::Write as _;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Instant;

use rustix::process::Signal;

pub use self::group::signal_group;
use self::group::{kill_with_parent, own_group, signal_group_of, stop};
pub use self::invocation::Invocation;
pub use self::lines::{LineSink, Lines};
use self::pipe::{Collector, Overflowed, decode, read_pipe};
use self::redact::redact_output;
pub use self::redact::redact_urls;
use crate::cancel::CancelToken;
use crate::error::ExecError;

pub const SHORT_TIMEOUT: Duration = Duration::from_secs(180);
pub const LONG_TIMEOUT: Duration = Duration::from_mins(15);
pub const POLL_INTERVAL: Duration = Duration::from_millis(50);
const MIN_POLL: Duration = Duration::from_millis(1);
/// Grandchildren may keep a finished command's pipes open.
const PIPE_GRACE: Duration = Duration::from_secs(5);
const LEFTOVER_GRACE: Duration = Duration::from_secs(1);
const TAIL_LINES: usize = 4;
const LOGGED_ARG_CHARS: usize = 160;

type Poll = fn(&mut Child) -> std::io::Result<Option<ExitStatus>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    code: Option<i32>,
    stdout: String,
    /// The stdout bytes when they were not valid UTF-8, since `stdout` then holds a lossy copy.
    raw_stdout: Option<Vec<u8>>,
    stderr: String,
}

impl Captured {
    #[must_use = "the output is only built"]
    pub fn new(code: Option<i32>, stdout: Vec<u8>, stderr: String) -> Self {
        let (stdout, raw_stdout) = decode(stdout);

        Self {
            code,
            stdout,
            raw_stdout,
            stderr,
        }
    }

    /// `None` when a signal ended the program.
    #[must_use = "only reads the exit code"]
    pub const fn code(&self) -> Option<i32> {
        self.code
    }

    #[must_use = "only reads the output"]
    pub fn stdout(&self) -> &str {
        &self.stdout
    }

    /// Spares copying large outputs such as evaluation results.
    #[must_use = "the output is the only result"]
    pub fn into_stdout(self) -> String {
        self.stdout
    }

    #[must_use = "only reads the output"]
    pub fn raw_stdout(&self) -> Option<&[u8]> {
        self.raw_stdout.as_deref()
    }

    #[must_use = "only reads the output"]
    pub fn stderr(&self) -> &str {
        &self.stderr
    }

    #[must_use = "only reads the exit code"]
    pub const fn success(&self) -> bool {
        matches!(self.code, Some(0))
    }

    /// For output that may name files, whose names need not be UTF-8.
    #[must_use = "only reads the output"]
    pub fn stdout_bytes(&self) -> &[u8] {
        self.raw_stdout.as_deref().unwrap_or(self.stdout.as_bytes())
    }
}

pub fn run_logged(invocation: Invocation<'_>, cancel: &CancelToken) -> Result<Captured, ExecError> {
    let failure = invocation.failure;
    let summarize = invocation.summarize;
    let started = Instant::now();
    let line = command_line(&invocation.program, &invocation.args);
    let name = display_name(&invocation.program).into_owned();

    if log::log_enabled!(target: "command", log::Level::Debug) {
        log::debug!(target: "command", "run: {line}");
    }

    let result = spawn_and_wait(invocation, cancel);
    let seconds = started.elapsed().as_secs_f32();

    match &result {
        Ok(captured) if captured.success() => {
            log::debug!(target: "command", "{name} finished in {seconds:.1}s");
            log::trace!(target: "command", "{name} stderr:\n{}", captured.stderr);
        }
        Ok(captured) => log::log!(
            target: "command",
            failure,
            "{line}\nfailed after {seconds:.1}s:\n{}",
            summarize(&captured.stderr)
        ),
        Err(error) => log::log!(target: "command", error.log_level(), "{line}\n{error}"),
    }

    result
}

#[must_use = "the tail is only built, nothing is logged"]
pub fn stderr_tail(stderr: &str) -> String {
    let mut tail: Vec<&str> = stderr
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.trim_start().is_empty())
        .rev()
        .take(TAIL_LINES)
        .collect();

    tail.reverse();
    tail.join("\n")
}

fn command_line(program: &OsStr, args: &[OsString]) -> String {
    args.iter()
        .fold(display_name(program).into_owned(), |mut line, arg| {
            let flat = redact_urls(&arg.to_string_lossy());
            line.push(' ');

            let mut chars = flat.chars();
            let shortened: String = chars.by_ref().take(LOGGED_ARG_CHARS).collect();
            line.push_str(&shortened);

            if chars.next().is_some() {
                line.push('…');
            }

            line
        })
}

fn display_name(program: &OsStr) -> Cow<'_, str> {
    program.to_string_lossy()
}

fn spawn_and_wait(invocation: Invocation<'_>, cancel: &CancelToken) -> Result<Captured, ExecError> {
    let Invocation {
        program,
        args,
        input,
        cwd,
        timeout,
        failure: _,
        summarize: _,
        max_output,
        env,
        stderr_lines,
    } = invocation;

    let name = display_name(&program);
    let mut command = Command::new(&program);
    command.envs(env);

    if let Some(dir) = cwd {
        if !dir.is_dir() {
            return Err(ExecError::NotADirectory {
                program: name.into_owned(),
                dir: dir.to_owned(),
            });
        }

        command.current_dir(dir);
    }

    own_group(&mut command);
    kill_with_parent(&mut command);

    let stdin_mode = if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    };

    let mut child = command
        .args(&args)
        .stdin(stdin_mode)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| ExecError::spawn(&name, &err))?;

    if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
        let text = text.to_owned();
        let owner = name.as_ref().to_owned();

        // A child that does not read its stdin must not block us.
        std::thread::spawn(move || {
            if let Err(err) = stdin.write_all(text.as_bytes()) {
                log::debug!("writing stdin of {owner} failed: {err}");
            }
        });
    }

    let limit = max_output.unwrap_or(usize::MAX);
    let mut stdout = read_pipe(child.stdout.take(), limit, None);
    let mut stderr = read_pipe(child.stderr.take(), limit, stderr_lines);
    let leader = child.id();
    let status = wait_for_exit(child, &name, timeout, cancel)?;

    end_leftovers(leader, &name, &mut stdout, &mut stderr);

    let stdout = take_output(stdout, &name, "stdout", limit)?;
    let (stderr, _) = decode(take_output(stderr, &name, "stderr", limit)?);

    Ok(Captured::new(status.code(), stdout, redact_output(&stderr)))
}

fn take_output(
    collector: Collector,
    program: &str,
    pipe: &str,
    limit: usize,
) -> Result<Vec<u8>, ExecError> {
    collector
        .take(program, pipe)
        .map_err(|Overflowed| ExecError::OutputTooLarge {
            program: program.to_owned(),
            limit,
        })
}

/// A grandchild that holds the pipes would otherwise keep the reader threads alive.
fn end_leftovers(leader: u32, program: &str, stdout: &mut Collector, stderr: &mut Collector) {
    let mut closed_by = |deadline: Instant| {
        let first = stdout.closed_by(deadline);
        stderr.closed_by(deadline) && first
    };

    if closed_by(Instant::now() + PIPE_GRACE) {
        return;
    }

    log::warn!("{program} exited but left processes holding its output, stopping them");
    signal_group_of(leader, Signal::TERM, program);

    if !closed_by(Instant::now() + LEFTOVER_GRACE) {
        signal_group_of(leader, Signal::KILL, program);
        closed_by(Instant::now() + LEFTOVER_GRACE);
    }
}

fn wait_for_exit(
    child: Child,
    program: &str,
    timeout: Duration,
    cancel: &CancelToken,
) -> Result<ExitStatus, ExecError> {
    wait_polling(child, program, timeout, cancel, Child::try_wait)
}

fn wait_polling(
    mut child: Child,
    program: &str,
    timeout: Duration,
    cancel: &CancelToken,
    poll: Poll,
) -> Result<ExitStatus, ExecError> {
    let started = Instant::now();
    let mut pause = MIN_POLL;

    loop {
        match poll(&mut child) {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(err) => {
                stop(child, program);
                return Err(ExecError::wait(program, &err));
            }
        }

        let cancelled = cancel.is_cancelled();

        if cancelled || started.elapsed() > timeout {
            stop(child, program);

            return Err(if cancelled {
                ExecError::Cancelled(Some(program.to_owned()))
            } else {
                ExecError::TimedOut {
                    program: program.to_owned(),
                    after: timeout,
                }
            });
        }

        std::thread::sleep(pause);
        pause = (pause * 2).min(POLL_INTERVAL);
    }
}

#[cfg(test)]
mod tests;

mod cancel;
mod handle;
mod question;
mod read;
mod spawn;
#[cfg(test)]
mod tests;

use core::sync::atomic::Ordering;
use core::time::Duration;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::sync::mpsc;
use std::time::Instant;

use cancel::{Cancellation, Stage, interrupt};
use drakeflake_exec::{LineSink, Lines};
pub use handle::{Answer, Pty};
use question::{Offered, looks_like_password_prompt, looks_like_question, question_core};
use read::read_output;
use spawn::spawn_in_pty;

use super::emulator::Emulator;
use super::operations::{Exclusive, Outcome};
use super::{ConsoleMsg, Question};

const PROMPT_QUIET: Duration = Duration::from_millis(250);

const POLL_INTERVAL: Duration = Duration::from_millis(100);

const FRAME_INTERVAL: Duration = Duration::from_millis(50);

const EXIT_GRACE: Duration = Duration::from_millis(500);

static SESSIONS: super::ids::Sequence = super::ids::Sequence::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Exit {
    Status(ExitStatus),
    NotStarted,
    Abandoned(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Visibility {
    Shown,
    Quiet,
}

/// Who reads the output: the Console when it is shown, and a line tap when one is given.
struct Watch {
    visibility: Visibility,
    lines: Option<LineSink>,
}

impl Watch {
    const fn shown() -> Self {
        Self {
            visibility: Visibility::Shown,
            lines: None,
        }
    }

    const fn quiet() -> Self {
        Self {
            visibility: Visibility::Quiet,
            lines: None,
        }
    }
}

struct Output<'a> {
    visibility: Visibility,
    screen: &'a mut Emulator,
    lines: Option<Lines>,
}

impl Output<'_> {
    fn feed(&mut self, bytes: &[u8]) {
        self.screen.feed(bytes);

        if let Some(tap) = &mut self.lines {
            tap.feed(bytes);
        }
    }
}

impl Exclusive {
    pub(super) fn stream_pty(&self, program: &OsStr, args: &[OsString], workdir: &Path) -> Outcome {
        let (exit, _) = self.run_pty(program, args, workdir, Watch::shown());
        self.report_exit(exit)
    }

    /// As [`Self::stream_pty`], and each output line also goes to `lines` while the program runs.
    pub(super) fn stream_pty_lines(
        &self,
        program: &OsStr,
        args: &[OsString],
        workdir: &Path,
        lines: LineSink,
    ) -> Outcome {
        let (exit, _) = self.run_pty(
            program,
            args,
            workdir,
            Watch {
                visibility: Visibility::Shown,
                lines: Some(lines),
            },
        );

        self.report_exit(exit)
    }

    pub(super) fn stream_pty_quiet(
        &self,
        program: &OsStr,
        args: &[OsString],
        workdir: &Path,
    ) -> Outcome {
        let (exit, screen) = self.run_pty(program, args, workdir, Watch::quiet());

        if !self.is_cancelled() && !matches!(exit, Exit::Status(status) if status.success()) {
            self.show_final(&screen);
        }

        self.report_exit(exit)
    }

    fn run_pty(
        &self,
        program: &OsStr,
        args: &[OsString],
        workdir: &Path,
        watch: Watch,
    ) -> (Exit, Emulator) {
        let name = program.to_string_lossy();
        let program_name = &*name;
        let size = self.pty().size();
        let mut screen = Emulator::new(usize::from(size.ws_col), usize::from(size.ws_row));

        let (mut child, master) = match spawn_in_pty(program, args, workdir, size) {
            Ok(spawned) => spawned,
            Err(err) => {
                self.console()
                    .error(format!("Cannot start {program_name}: {err}"));
                return (Exit::NotStarted, screen);
            }
        };

        log::debug!(
            "started {program_name} {args:?} in a pseudo-terminal (pid {}, cwd {})",
            child.id(),
            workdir.display()
        );

        self.pty().attach(
            master
                .try_clone()
                .inspect_err(|err| log::warn!("cannot answer {program_name}'s questions: {err}"))
                .ok(),
        );
        let (sender, receiver) = mpsc::channel();
        let stop_reader = read_output(master, sender);
        let mut output = Output {
            visibility: watch.visibility,
            screen: &mut screen,
            lines: watch.lines.map(Lines::new),
        };

        let exit = self.pump_pty(program_name, &mut child, &receiver, &mut output);

        if let Some(tap) = &mut output.lines {
            tap.finish();
        }

        log::debug!("{program_name} exited: {exit:?}");

        if matches!(exit, Exit::Abandoned(_))
            && let Err(err) = super::terminal::reap(child)
        {
            log::warn!("cannot wait for {program_name} in the background: {err}");
        }

        // Relaxed: the flag only ends the loop, the bytes travel through the channel.
        stop_reader.store(true, Ordering::Relaxed);
        self.pty().detach();
        self.mail().console.post(ConsoleMsg::Prompt(None));
        (exit, screen)
    }

    fn pump_pty(
        &self,
        program: &str,
        child: &mut Child,
        receiver: &mpsc::Receiver<Vec<u8>>,
        output: &mut Output<'_>,
    ) -> Exit {
        let session = super::ids::ConsoleSession::issue(&SESSIONS);
        let mut last_output = Instant::now();
        let mut last_shown = Instant::now();
        let mut prompted = Offered::default();
        let mut cancellation = Cancellation::default();
        let mut reader_open = true;

        loop {
            let wait = if output.screen.is_dirty() {
                FRAME_INTERVAL.saturating_sub(last_shown.elapsed())
            } else {
                POLL_INTERVAL
            };

            if reader_open {
                match receiver.recv_timeout(wait) {
                    Ok(bytes) => {
                        output.feed(&bytes);
                        last_output = Instant::now();

                        feed_queued(output, receiver);
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        reader_open = false;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            } else {
                std::thread::sleep(wait);
            }

            if output.visibility == Visibility::Shown && last_shown.elapsed() >= FRAME_INTERVAL {
                self.show(session, output.screen);
                last_shown = Instant::now();
            }

            self.offer_question(output.screen, last_output, &mut prompted);

            let size = self.pty().size();
            output
                .screen
                .resize(usize::from(size.ws_col), usize::from(size.ws_row));

            if self.poll_cancellation(program, child, &mut cancellation) {
                return Exit::Abandoned(child.id());
            }

            match child.try_wait() {
                Ok(Some(status)) => {
                    if reader_open {
                        drain_after_exit(output, receiver);
                    }

                    if output.visibility == Visibility::Shown {
                        self.show(session, output.screen);
                    }

                    log_screen(program, output.screen, status);
                    return Exit::Status(status);
                }
                Ok(None) => {}
                Err(err) => {
                    self.console()
                        .error(format!("Waiting for {program} failed: {err}"));
                    return Exit::Abandoned(child.id());
                }
            }
        }
    }

    fn show(&self, session: super::ids::ConsoleSession, screen: &mut Emulator) {
        if let Some(changes) = screen.take_changes() {
            self.mail()
                .console
                .post(ConsoleMsg::Screen { session, changes });
        }
    }

    fn poll_cancellation(
        &self,
        program: &str,
        child: &mut Child,
        cancellation: &mut Cancellation,
    ) -> bool {
        if !self.is_cancelled() {
            return false;
        }

        if cancellation.step(program, child) == Some(Stage::Interrupt) {
            self.pty().with_input(|input| interrupt(program, input));
        }

        if cancellation.overdue(Instant::now()) {
            self.console().error(format!(
                "{program} did not stop after SIGKILL. Giving up waiting for it"
            ));
            return true;
        }

        false
    }

    fn show_final(&self, screen: &Emulator) {
        let rows: Vec<String> = screen
            .rows()
            .map(|row| row.text())
            .filter(|row| !row.trim().is_empty())
            .collect();

        if !rows.is_empty() {
            self.mail().console.post(ConsoleMsg::Lines(rows));
        }
    }

    fn offer_question(&self, screen: &Emulator, last_output: Instant, prompted: &mut Offered) {
        if last_output.elapsed() < PROMPT_QUIET {
            return;
        }

        let Some(question) = screen.unfinished_line().map(|line| line.trim().to_owned()) else {
            return;
        };

        let password = looks_like_password_prompt(&question) && !self.pty().echoes();

        if (password || looks_like_question(&question)) && prompted.is_new(&question, last_output) {
            log::debug!("question detected (password: {password}): {question}");
            prompted.record(&question, last_output);
            self.mail().console.post(ConsoleMsg::Prompt(Some(Question {
                core: question_core(&question),
                text: question,
                password,
            })));
        }
    }

    fn report_exit(&self, exit: Exit) -> Outcome {
        match exit {
            Exit::Status(status) if status.success() => {
                self.console().log("Finished successfully.");
                Outcome::Succeeded
            }
            Exit::Status(status) if self.is_cancelled() => {
                self.console().warn(format!("Cancelled ({status})."));
                Outcome::Cancelled
            }
            Exit::Status(status) => {
                self.console().error(format!("Failed ({status})."));
                Outcome::Failed
            }
            Exit::NotStarted if self.is_cancelled() => {
                self.console().warn("Cancelled.");
                Outcome::Cancelled
            }
            Exit::NotStarted => Outcome::Failed,
            Exit::Abandoned(pid) => {
                self.console().error(format!(
                    "Gave up waiting. The program is still running (pid {pid})."
                ));
                Outcome::Failed
            }
        }
    }
}

fn feed_queued(output: &mut Output<'_>, receiver: &mpsc::Receiver<Vec<u8>>) {
    for bytes in receiver.try_iter() {
        output.feed(&bytes);
    }
}

fn drain_after_exit(output: &mut Output<'_>, receiver: &mpsc::Receiver<Vec<u8>>) {
    let deadline = Instant::now() + EXIT_GRACE;

    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match receiver.recv_timeout(left) {
            Ok(bytes) => output.feed(&bytes),
            Err(_) => return,
        }
    }
}

fn log_screen(program: &str, screen: &Emulator, status: ExitStatus) {
    let level = if status.success() {
        log::Level::Debug
    } else {
        log::Level::Warn
    };

    if log::log_enabled!(target: "console", level) {
        let text = screen
            .rows()
            .map(|row| row.text())
            .collect::<Vec<_>>()
            .join("\n");

        log::log!(target: "console", level, "{program} output:\n{text}");
    }
}

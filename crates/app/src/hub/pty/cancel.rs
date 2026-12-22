use core::time::Duration;
use std::fs::File;
use std::io::Write as _;
use std::process::Child;
use std::time::Instant;

use drakeflake_exec::signal_group;
use rustix::process::Signal;

const TERM_AFTER: Duration = Duration::from_secs(1);

const KILL_AFTER: Duration = Duration::from_secs(2);

/// The operation slot must free even when a `SIGKILL`ed program cannot die.
const KILL_GRACE: Duration = Duration::from_secs(10);

const INTERRUPT: u8 = 0x03;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Stage {
    Interrupt,
    Terminate,
    Kill,
}

#[derive(Debug, Default)]
pub(super) enum Cancellation {
    #[default]
    Idle,
    Sent {
        stage: Stage,
        started: Instant,
    },
    Killed {
        at: Instant,
    },
}

impl Cancellation {
    fn due(&mut self, now: Instant) -> Option<Stage> {
        let (next, started) = match *self {
            Self::Idle => (Stage::Interrupt, now),
            Self::Sent { stage, started } => {
                let elapsed = now.saturating_duration_since(started);

                match stage {
                    Stage::Interrupt if elapsed >= TERM_AFTER => (Stage::Terminate, started),
                    Stage::Terminate if elapsed >= TERM_AFTER + KILL_AFTER => {
                        (Stage::Kill, started)
                    }
                    Stage::Interrupt | Stage::Terminate | Stage::Kill => return None,
                }
            }
            Self::Killed { at: _ } => return None,
        };

        *self = match next {
            Stage::Kill => Self::Killed { at: now },
            Stage::Interrupt | Stage::Terminate => Self::Sent {
                stage: next,
                started,
            },
        };

        Some(next)
    }

    /// Sends the signal that is due. Ctrl-C is left to the caller, which holds the terminal input
    /// only for that write.
    pub(super) fn step(&mut self, program: &str, child: &mut Child) -> Option<Stage> {
        let stage = self.due(Instant::now())?;

        match stage {
            Stage::Interrupt => log::debug!("cancelled: sending Ctrl-C to {program}"),
            Stage::Terminate => {
                log::debug!("cancelled: {program} ignored Ctrl-C, sending SIGTERM");
                signal_group(child, Signal::TERM, program);
            }
            Stage::Kill => {
                log::warn!("cancelled: {program} ignored SIGTERM, sending SIGKILL");
                signal_group(child, Signal::KILL, program);

                if let Err(err) = child.kill() {
                    log::debug!("cannot kill {program} directly: {err}");
                }
            }
        }

        Some(stage)
    }

    pub(super) fn overdue(&self, now: Instant) -> bool {
        match *self {
            Self::Killed { at } => now.saturating_duration_since(at) >= KILL_GRACE,
            Self::Idle
            | Self::Sent {
                stage: _,
                started: _,
            } => false,
        }
    }
}

pub(super) fn interrupt(program: &str, terminal: Option<&mut File>) {
    let written =
        terminal.map_or_else(|| Err(std::io::Error::other("no terminal")), send_interrupt);

    if let Err(err) = written {
        log::warn!("cannot send Ctrl-C to {program}: {err}");
    }
}

fn send_interrupt(master: &mut File) -> std::io::Result<()> {
    master.write_all(&[INTERRUPT])?;
    master.flush()
}

#[cfg(test)]
mod tests;

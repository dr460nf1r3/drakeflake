use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::fs::File;
use std::io::Write as _;
use std::sync::{Mutex, mpsc};

use crate::hub::{ConsoleMsg, Mailbox, lock};

/// nh and nom fill lines to the terminal's width and fit their live tree
/// to its height. The fallback is wide enough for nh's diff tables.
pub(super) const TERMINAL_ROWS: u16 = 40;
pub(super) const TERMINAL_COLUMNS: u16 = 140;
const MIN_COLUMNS: u16 = 40;
const MAX_COLUMNS: u16 = 400;
const MIN_ROWS: u16 = 10;
const MAX_ROWS: u16 = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

impl Answer {
    pub const fn word(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
        }
    }

    const fn letter(self) -> &'static str {
        match self {
            Self::Yes => "y",
            Self::No => "n",
        }
    }
}

#[derive(Default)]
pub struct Pty {
    input: Mutex<Option<File>>,
    size: AtomicU32,
    whole_words: AtomicBool,
    /// nh ends with an error and the place in its source when its last question gets a no.
    ends_on_no: AtomicBool,
    declined: AtomicBool,
    /// Set while the app itself asks, with no program running.
    own_question: Mutex<Option<mpsc::Sender<Answer>>>,
}

impl Pty {
    pub(super) fn attach(&self, master: Option<File>) {
        *lock(&self.input) = master;
        self.ends_on_no.store(false, Ordering::Relaxed);
        self.declined.store(false, Ordering::Relaxed);
    }

    pub(super) fn detach(&self) {
        lock(&self.input).take();
    }

    pub fn set_size(&self, columns: u16, rows: u16) {
        let size = window_size(
            columns.clamp(MIN_COLUMNS, MAX_COLUMNS),
            rows.clamp(MIN_ROWS, MAX_ROWS),
        );

        let packed = (u32::from(size.ws_col) << 16_u32) | u32::from(size.ws_row);
        if self.size.swap(packed, Ordering::Relaxed) == packed {
            return;
        }

        log::debug!("terminal size: {} × {}", size.ws_col, size.ws_row);

        if let Some(master) = lock(&self.input).as_ref()
            && let Err(err) = rustix::termios::tcsetwinsize(master, size)
        {
            log::debug!("cannot resize the running program's terminal: {err}");
        }
    }

    pub(super) fn size(&self) -> rustix::termios::Winsize {
        let packed = self.size.load(Ordering::Relaxed);
        let half = |bits: u32| u16::try_from(bits & 0xffff).unwrap_or(u16::MAX);

        if packed == 0 {
            window_size(TERMINAL_COLUMNS, TERMINAL_ROWS)
        } else {
            window_size(half(packed >> 16), half(packed))
        }
    }

    pub fn answer(&self, console: &Mailbox<ConsoleMsg>, answer: Answer) {
        log::debug!("answering {}", answer.word());

        // After a cancel nobody waits any more, and the answer belongs to the program.
        if let Some(asked) = lock(&self.own_question).take()
            && asked.send(answer).is_ok()
        {
            return;
        }

        let typed = if self.whole_words.load(Ordering::Relaxed) {
            answer.word()
        } else {
            answer.letter()
        };

        if answer == Answer::No && self.ends_on_no.load(Ordering::Relaxed) {
            self.declined.store(true, Ordering::Relaxed);
        }

        self.send("answer", &[typed.as_bytes(), b"\n"], console);
    }

    pub(in crate::hub) fn wait_for_answer(&self) -> mpsc::Receiver<Answer> {
        let (sender, answers) = mpsc::channel();
        *lock(&self.own_question) = Some(sender);
        answers
    }

    pub(super) fn is_declined(&self) -> bool {
        self.declined.load(Ordering::Relaxed)
    }

    pub(in crate::hub) fn expect(&self, whole_words: bool, ends_on_no: bool) {
        self.whole_words.store(whole_words, Ordering::Relaxed);
        self.ends_on_no.store(ends_on_no, Ordering::Relaxed);
    }

    pub fn answer_secret(&self, console: &Mailbox<ConsoleMsg>, secret: &str) {
        if self.echoes() {
            log::warn!(
                "password not sent: the terminal echoes input, so no password is being read"
            );
            console.post(ConsoleMsg::Prompt(None));
            return;
        }

        log::debug!("sending the password to the running program");
        self.send("password", &[secret.as_bytes(), b"\n"], console);
    }

    pub(super) fn echoes(&self) -> bool {
        lock(&self.input).as_ref().is_none_or(|master| {
            rustix::termios::tcgetattr(master).map_or(true, |attrs| {
                attrs
                    .local_modes
                    .contains(rustix::termios::LocalModes::ECHO)
            })
        })
    }

    pub(super) fn with_input<T>(&self, use_input: impl FnOnce(Option<&mut File>) -> T) -> T {
        use_input(lock(&self.input).as_mut())
    }

    fn send(&self, what: &str, parts: &[&[u8]], console: &Mailbox<ConsoleMsg>) {
        if let Some(input) = lock(&self.input).as_mut() {
            let written = parts
                .iter()
                .try_for_each(|part| input.write_all(part))
                .and_then(|()| input.flush());

            if let Err(err) = written {
                log::warn!("cannot send the {what} to the program: {err}");
            }
        } else {
            log::warn!("{what} ignored: no program is running");
        }

        console.post(ConsoleMsg::Prompt(None));
    }
}

pub(super) const fn window_size(columns: u16, rows: u16) -> rustix::termios::Winsize {
    rustix::termios::Winsize {
        ws_row: rows,
        ws_col: columns,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}

mod conflicts;
mod diff;
mod explanation;
mod html;
mod item;
mod kind;
mod screen;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::sync::Arc;

use conflicts::Conflicts;
use explanation::Explanations;
use qtbridge::{QListModel, QListModelBase as _, qobject};
use serde::Deserialize as _;
use serde_json::Value;

pub use self::item::LogLine;
use crate::hub::{Answer, ConsoleSession, Hub, explain, system};
use crate::models::count_i32;
use crate::models::vec_model::handle_all;

const MAX_LOG_LINES: usize = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ScreenBlock {
    session: ConsoleSession,
    base: usize,
    rows: usize,
    /// Leading rows dropped with the oldest lines while the block sat at the top.
    clipped: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PromptKind {
    YesNo,
    Password,
}

struct ActivePrompt {
    text: String,
    core: String,
    kind: PromptKind,
}

#[derive(Default)]
pub struct ConsoleModel {
    hub: Arc<Hub>,
    log: VecDeque<LogLine>,
    palette: Vec<String>,
    screen_block: Option<ScreenBlock>,
    prompt: Option<ActivePrompt>,
    /// Questions shown in the answer bar. Log lines repeating them are hidden.
    asked: Vec<String>,
    conflicts: Conflicts,
    explanations: Explanations,
}

impl QListModel for ConsoleModel {
    type Item = LogLine;

    fn len(&self) -> usize {
        self.log.len()
    }

    fn get(&self, index: usize) -> Option<&Self::Item> {
        self.log.get(self.mirror(index)?)
    }

    fn set_unnotified(&mut self, index: usize, value: Self::Item) -> bool {
        self.mirror(index)
            .and_then(|position| self.log.get_mut(position))
            .map(|line| *line = value)
            .is_some()
    }

    fn push_unnotified(&mut self, value: Self::Item) {
        self.log.push_front(value);
    }

    fn insert_unnotified(&mut self, index: usize, value: Self::Item) {
        let position = self.log.len().saturating_sub(index);
        self.log.insert(position, value);
    }

    fn pop_unnotified(&mut self) -> Option<Self::Item> {
        self.log.pop_front()
    }

    fn remove_unnotified(&mut self, index: usize) -> Self::Item {
        self.mirror(index)
            .and_then(|position| self.log.remove(position))
            .unwrap_or_default()
    }

    fn reset_unnotified(&mut self) {
        self.log.clear();
    }
}

impl ConsoleModel {
    #[must_use = "the model is only built"]
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }
}

#[qobject(Base = QListModel)]
impl ConsoleModel {
    qproperty!("line_count", Read = line_count, Notify = state_changed);
    qproperty!("last_line", Read = last_line, Notify = state_changed);
    qproperty!("prompt", Read = prompt, Notify = state_changed);
    qproperty!("prompt_core", Read = prompt_core, Notify = state_changed);
    qproperty!(
        "prompt_password",
        Read = prompt_password,
        Notify = state_changed
    );
    qproperty!("conflicts", Read = conflicts, Notify = state_changed);
    qproperty!("explanations", Read = explanations, Notify = state_changed);

    pub fn line_count(&self) -> i32 {
        count_i32(self.log.len())
    }

    pub fn last_line(&self) -> String {
        self.log
            .iter()
            .rev()
            .filter(|line| !line.hidden)
            .find_map(|line| kind::progress_of(&line.text))
            .unwrap_or_default()
            .to_owned()
    }

    pub fn conflicts(&self) -> Value {
        self.conflicts.json()
    }

    pub fn explanations(&self) -> Value {
        self.explanations.json()
    }

    pub fn prompt(&self) -> String {
        self.prompt
            .as_ref()
            .map(|prompt| prompt.text.clone())
            .unwrap_or_default()
    }

    pub fn prompt_core(&self) -> String {
        self.prompt
            .as_ref()
            .map(|prompt| prompt.core.clone())
            .unwrap_or_default()
    }

    pub fn prompt_password(&self) -> bool {
        self.prompt
            .as_ref()
            .is_some_and(|prompt| prompt.kind == PromptKind::Password)
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().console.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    /// Answer the running program's password prompt (the text is never logged).
    #[qslot]
    pub fn answer_password(&mut self, password: String) {
        let prompt = self.prompt.take().map(|prompt| prompt.text);
        log::info!("password sent for {prompt:?}");
        self.hub.answer_secret(&password);
        self.state_changed();
    }

    #[qslot]
    pub fn answer_yes(&mut self) {
        self.answer(Answer::Yes);
        self.state_changed();
    }

    #[qslot]
    pub fn answer_no(&mut self) {
        self.answer(Answer::No);
        self.state_changed();
    }

    #[qslot]
    pub fn clear_log(&mut self) {
        log::debug!("console cleared ({} lines)", self.log.len());
        self.reset();
        self.screen_block = None;
        self.state_changed();
    }

    #[qslot]
    pub fn retry_with_backups(&self) {
        if let Err(error) = system::retry_with_backups(&self.hub) {
            self.hub.log_warn(error.to_string());
        }
    }

    /// Evaluates again to name the files of the flake that the error came through.
    #[qslot]
    pub fn trace_error(&mut self) {
        self.explanations.forget_trace();
        self.explanations.request.ask((), explain::trace(&self.hub));
        self.state_changed();
    }

    #[qslot]
    pub fn show_unit_log(&self, unit: String, of_user: bool) {
        if let Err(error) = explain::show_unit_log(&self.hub, &unit, of_user) {
            self.hub.log_warn(error.to_string());
        }
    }

    #[qslot]
    pub fn log_text(&self) -> String {
        self.log
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[qslot]
    pub fn set_terminal_size(&self, columns: i32, rows: i32) {
        let size = |value: i32| u16::try_from(value.max(0_i32)).unwrap_or(u16::MAX);
        self.hub.set_terminal_size(size(columns), size(rows));
    }

    #[qslot]
    pub fn set_console_palette(&mut self, palette: Value) {
        let palette = Vec::<String>::deserialize(&palette).unwrap_or_else(|error| {
            log::warn!("invalid console palette from QML ({error}). Using default colours");
            Vec::new()
        });

        self.recolour(palette);
    }
}

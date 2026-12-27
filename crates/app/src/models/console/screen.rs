use qtbridge::QListModelBase as _;

use super::conflicts::Conflicts;
use super::html::row_to_html;
use super::kind::is_prompt_line;
use super::{ActivePrompt, ConsoleModel, LogLine, MAX_LOG_LINES, PromptKind, ScreenBlock, diff};
use crate::hub::emulator::{Changes, Row};
use crate::hub::{Answer, ConsoleMsg, ConsoleSession, Question};

impl ConsoleModel {
    /// The deque is oldest first and the model newest first, so a line printed above
    /// nom's live tree leaves the tree in place.
    pub(super) fn mirror(&self, position: usize) -> Option<usize> {
        self.log.len().checked_sub(position + 1)
    }

    fn set_line(&mut self, position: usize, line: LogLine) {
        if let Some(index) = self.mirror(position) {
            self.set(index, line);
        }
    }

    fn insert_line(&mut self, position: usize, line: LogLine) {
        let index = self.log.len().saturating_sub(position);
        self.insert(index, line);
    }

    fn remove_line(&mut self, position: usize) {
        if let Some(index) = self.mirror(position) {
            self.remove(index);
        }
    }

    pub(super) fn handle(&mut self, message: ConsoleMsg) {
        match message {
            ConsoleMsg::Lines(lines) => {
                for text in lines {
                    self.append(LogLine::printed(text, &self.asked));
                }
            }
            ConsoleMsg::Error(text) => self.append(LogLine::error(text)),
            ConsoleMsg::Screen { session, changes } => self.apply_screen(session, changes),
            ConsoleMsg::Prompt(question) => self.on_prompt(question),
            ConsoleMsg::HomeConflict(None) => self.conflicts = Conflicts::default(),
            ConsoleMsg::HomeConflict(Some(conflict)) => self.conflicts.add(conflict),
            ConsoleMsg::Explain(message) => self.explanations.handle(message),
        }
    }

    pub(super) fn answer(&mut self, answer: Answer) {
        let prompt = self.prompt.take().map(|prompt| prompt.text);
        log::info!("answered {} to {prompt:?}", answer.word());
        self.hub.answer(answer);
    }

    fn append(&mut self, line: LogLine) {
        if self.log.len() >= MAX_LOG_LINES {
            self.drop_oldest();
        }

        self.insert(0, line);
    }

    fn apply_screen(&mut self, session: ConsoleSession, changes: Changes) {
        let block = match self.screen_block {
            Some(block) if block.session == session => block,
            None | Some(_) => ScreenBlock {
                session,
                base: self.log.len(),
                rows: 0,
                clipped: 0,
            },
        };

        let left = changes.scrolled.len();
        let mut rows = changes.scrolled;
        rows.extend(changes.rows);
        let hidden = block.clipped.saturating_sub(changes.first);
        rows.drain(..hidden.min(rows.len()));

        let start = (block.base + changes.first.saturating_sub(block.clipped)).min(self.log.len());
        let end =
            (block.base + block.rows.saturating_sub(block.clipped)).clamp(start, self.log.len());

        let hunks = {
            let old: Vec<&Row> = self.log.range(start..end).map(|line| &line.row).collect();

            let new: Vec<&Row> = rows.iter().collect();
            diff::hunks(&old, &new)
        };

        // Bottom up: the rows of the stretches above keep their positions.
        for hunk in hunks.iter().rev() {
            let at = start + hunk.old_start;
            for offset in 0..hunk.added {
                let row = rows
                    .get_mut(hunk.new_start + offset)
                    .map(core::mem::take)
                    .unwrap_or_default();

                let line = self.line_from(row);
                if offset < hunk.removed {
                    self.set_line(at + offset, line);
                } else {
                    self.insert_line(at + offset, line);
                }
            }

            for _ in hunk.added..hunk.removed {
                self.remove_line(at + hunk.added);
            }
        }

        self.screen_block = Some(ScreenBlock {
            session,
            base: block.base + left.saturating_sub(block.clipped),
            rows: changes.total,
            clipped: block.clipped.saturating_sub(left).min(changes.total),
        });

        while self.log.len() > MAX_LOG_LINES {
            self.drop_oldest();
        }
    }

    fn drop_oldest(&mut self) {
        self.pop();
        if let Some(shown) = self.screen_block.as_mut() {
            if shown.base == 0 {
                shown.clipped = (shown.clipped + 1).min(shown.rows);
            } else {
                shown.base -= 1;
            }
        }
    }

    fn line_from(&self, row: Row) -> LogLine {
        let html = row_to_html(&row, &self.palette);
        LogLine::new(row.text(), html, row, &self.asked)
    }

    pub(super) fn recolour(&mut self, palette: Vec<String>) {
        if palette == self.palette {
            return;
        }

        log::debug!("console palette changed: {palette:?}");
        self.palette = palette;

        for position in 0..self.log.len() {
            let Some(line) = self.log.get(position).filter(|line| !line.row.is_empty()) else {
                continue;
            };

            let recoloured = LogLine {
                html: row_to_html(&line.row, &self.palette),
                ..line.clone()
            };

            self.set_line(position, recoloured);
        }
    }

    fn on_prompt(&mut self, question: Option<Question>) {
        if let Some(asked) = question.as_ref().filter(|question| !question.password) {
            self.remember(&asked.core);
        }

        self.prompt = question.map(|question| ActivePrompt {
            kind: if question.password {
                PromptKind::Password
            } else {
                PromptKind::YesNo
            },
            text: question.text,
            core: question.core,
        });
    }

    /// Lines printed before the question was known repeat it too, so they are checked again.
    fn remember(&mut self, core: &str) {
        if core.is_empty() || self.asked.iter().any(|known| known == core) {
            return;
        }

        self.asked.push(core.to_owned());

        let changed: Vec<(usize, LogLine)> = self
            .log
            .iter()
            .enumerate()
            .filter_map(|(position, line)| {
                let hidden = is_prompt_line(&line.text, &self.asked);
                (hidden != line.hidden).then(|| {
                    let updated = LogLine {
                        hidden,
                        ..line.clone()
                    };

                    (position, updated)
                })
            })
            .collect();

        for (position, line) in changed {
            self.set_line(position, line);
        }
    }
}

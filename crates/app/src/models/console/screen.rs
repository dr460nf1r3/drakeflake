use qtbridge::QListModelBase as _;

use super::html::row_to_html;
use super::{ActivePrompt, ConsoleModel, LogLine, MAX_LOG_LINES, PromptKind, ScreenBlock, diff};
use crate::hub::emulator::{Changes, Row};
use crate::hub::{Answer, ConsoleMsg, ConsoleSession, Question};

impl ConsoleModel {
    /// The deque is oldest first and the model newest first, so a line printed above
    /// nom's live tree leaves the tree in place. Maps a deque position to a model
    /// index and back.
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
            ConsoleMsg::Lines(lines) => self.append(lines),
            ConsoleMsg::Screen { session, changes } => self.apply_screen(session, changes),
            ConsoleMsg::Prompt(question) => self.on_prompt(question),
        }
    }

    pub(super) fn answer(&mut self, answer: Answer) {
        let prompt = self.prompt.take().map(|prompt| prompt.text);
        log::info!("answered {} to {prompt:?}", answer.word());
        self.hub.answer(answer);
    }

    fn append(&mut self, lines: Vec<String>) {
        for text in lines {
            if self.log.len() >= MAX_LOG_LINES {
                self.drop_oldest();
            }

            self.insert(
                0,
                LogLine {
                    text,
                    ..LogLine::default()
                },
            );
        }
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

        let mut rows = changes.rows;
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
            rows: changes.total,
            clipped: block.clipped.min(changes.total),
            ..block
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
        LogLine {
            text: row.text(),
            html: row_to_html(&row, &self.palette),
            row,
        }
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
                text: line.text.clone(),
                row: line.row.clone(),
            };

            self.set_line(position, recoloured);
        }
    }

    fn on_prompt(&mut self, question: Option<Question>) {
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
}

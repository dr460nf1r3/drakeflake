mod style;
#[cfg(test)]
mod tests;

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Config, Term, TermDamage};
use alacritty_terminal::vte::ansi::Processor;
#[cfg(test)]
pub use style::Span;
pub use style::{Attrs, Colour, Row, Style};

#[derive(Debug, PartialEq, Eq)]
pub struct Changes {
    pub first: usize,
    pub rows: Vec<Row>,
    pub total: usize,
}

pub struct Emulator {
    term: Term<VoidListener>,
    parser: Processor,
    dirty: bool,
}

#[derive(Debug)]
struct Size {
    columns: usize,
    lines: usize,
}

impl Size {
    fn new(columns: usize, lines: usize) -> Self {
        Self {
            columns: columns.max(1),
            lines: lines.max(1),
        }
    }
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.lines
    }

    fn screen_lines(&self) -> usize {
        self.lines
    }

    fn columns(&self) -> usize {
        self.columns
    }
}

impl Emulator {
    pub fn new(columns: usize, lines: usize) -> Self {
        let config = Config {
            scrolling_history: 0,
            ..Default::default()
        };

        let mut emulator = Self {
            term: Term::new(config, &Size::new(columns, lines), VoidListener),
            parser: Processor::new(),
            dirty: false,
        };

        emulator.term.reset_damage();
        emulator
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut self.term, bytes);
        self.dirty = true;
    }

    pub fn resize(&mut self, columns: usize, lines: usize) {
        let size = Size::new(columns, lines);

        if size.columns == self.term.columns() && size.lines == self.term.screen_lines() {
            return;
        }

        self.term.resize(size);
        self.dirty = true;
    }

    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn take_changes(&mut self) -> Option<Changes> {
        if !self.dirty {
            return None;
        }

        self.dirty = false;
        let damaged = match self.term.damage() {
            TermDamage::Full => Some(0),
            TermDamage::Partial(damaged) => damaged.map(|bounds| bounds.line).min(),
        };

        self.term.reset_damage();

        let total = self.content_lines();
        let last = self.term.screen_lines().saturating_sub(1);
        let first = damaged.map_or(0, |first| first.min(last).min(total));
        let rows = (first..total).map(|line| self.render(line)).collect();

        Some(Changes { first, rows, total })
    }

    fn content_lines(&self) -> usize {
        (0..self.term.screen_lines())
            .rfind(|line| !self.line_is_blank(*line))
            .map_or(0, |last| last + 1)
    }

    pub fn rows(&self) -> impl Iterator<Item = Row> {
        (0..self.content_lines()).map(|line| self.render(line))
    }

    pub fn unfinished_line(&self) -> Option<String> {
        let point = self.term.grid().cursor.point;
        let cursor = usize::try_from(point.line.0).ok()?;

        let lines = self.term.screen_lines();

        if cursor >= lines || self.line_is_blank(cursor) {
            return None;
        }

        if (cursor + 1..lines).any(|line| !self.line_is_blank(line)) {
            return None;
        }

        Some(self.render(cursor).text())
    }

    /// Lines always fit an `i32`, the terminal is a few hundred tall.
    fn cells(&self, line: usize) -> impl Iterator<Item = &Cell> {
        let row = &self.term.grid()[Line(i32::try_from(line).unwrap_or(0_i32))];
        row.into_iter().take(self.term.columns())
    }

    fn line_is_blank(&self, line: usize) -> bool {
        self.cells(line).all(|cell| cell.c == ' ' || cell.c == '\0')
    }

    fn render(&self, line: usize) -> Row {
        let mut out = Row::default();

        for cell in self.cells(line) {
            if cell.flags.contains(Flags::WIDE_CHAR_SPACER)
                || cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }

            out.push(Style::from(cell), cell.c);
        }

        out.trim_end();
        out
    }
}

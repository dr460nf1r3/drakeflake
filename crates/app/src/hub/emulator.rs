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

const ERASE_LINE: &[u8] = b"\x1b[K";
/// More than the Console keeps, so a burst of output between two frames loses nothing that it would show.
const HISTORY: usize = 10_000;

#[derive(Debug, PartialEq, Eq)]
pub struct Changes {
    /// Rows that left the screen at the top. They follow what left it before.
    pub scrolled: Vec<Row>,
    pub first: usize,
    pub rows: Vec<Row>,
    pub total: usize,
}

pub struct Emulator {
    term: Term<VoidListener>,
    parser: Processor,
    dirty: bool,
    /// The cursor went back to the start of a line of dots, and nothing came after them yet.
    before_dots: bool,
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
            scrolling_history: HISTORY,
            ..Default::default()
        };

        let mut emulator = Self {
            term: Term::new(config, &Size::new(columns, lines), VoidListener),
            parser: Processor::new(),
            dirty: false,
            before_dots: false,
        };

        emulator.term.reset_damage();
        emulator
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        for line in bytes.split_inclusive(|byte| *byte == b'\n') {
            let text = line.strip_suffix(b"\n").unwrap_or(line);

            if self.before_dots && !text.trim_ascii().is_empty() {
                self.parser.advance(&mut self.term, ERASE_LINE);
                self.before_dots = false;
            }

            self.parser.advance(&mut self.term, text);

            if text.len() < line.len() {
                self.before_dots = !self.before_dots && self.is_on_dots();
                let end: &[u8] = if self.before_dots { b"\r" } else { b"\n" };
                self.parser.advance(&mut self.term, end);
            }
        }

        self.dirty = true;
    }

    /// wget writes a line of dots for every 50 KiB where it sees no terminal. The next takes its place.
    fn is_on_dots(&self) -> bool {
        let text = self.render_row(self.term.grid().cursor.point.line).text();
        let mut words = text.split_whitespace();

        let is_count = |word: &str| {
            word.strip_suffix('K')
                .is_some_and(|count| count.parse::<u64>().is_ok())
        };

        words.next().is_some_and(is_count)
            && words
                .next()
                .is_some_and(|dots| dots.chars().all(|ch| ch == '.'))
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
        let scrolled: Vec<Row> = self.history().collect();
        let first = damaged
            .filter(|_| scrolled.is_empty())
            .map_or(0, |first| first.min(last).min(total));

        let rows = (first..total).map(|line| self.render(line)).collect();

        self.term.grid_mut().clear_history();

        Some(Changes {
            scrolled,
            first,
            rows,
            total,
        })
    }

    fn history(&self) -> impl Iterator<Item = Row> {
        let lines = i32::try_from(self.term.history_size()).unwrap_or(i32::MAX);

        (-lines..0_i32).map(|line| self.render_row(Line(line)))
    }

    fn content_lines(&self) -> usize {
        (0..self.term.screen_lines())
            .rfind(|line| !self.line_is_blank(*line))
            .map_or(0, |last| last + 1)
    }

    pub fn rows(&self) -> impl Iterator<Item = Row> {
        self.history()
            .chain((0..self.content_lines()).map(|line| self.render(line)))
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

    fn cells(&self, line: Line) -> impl Iterator<Item = &Cell> {
        let row = &self.term.grid()[line];
        row.into_iter().take(self.term.columns())
    }

    fn line_is_blank(&self, line: usize) -> bool {
        self.cells(screen_line(line))
            .all(|cell| matches!(cell.c, ' ' | '\0' | '\t'))
    }

    fn render(&self, line: usize) -> Row {
        self.render_row(screen_line(line))
    }

    fn render_row(&self, line: Line) -> Row {
        let mut out = Row::default();

        for cell in self.cells(line) {
            if cell.flags.contains(Flags::WIDE_CHAR_SPACER)
                || cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }

            // The first cell of a tab holds the tab itself, and the others are blank.
            let shown = if cell.c == '\t' { ' ' } else { cell.c };
            let style = Style::from(cell);
            out.push(style, shown);

            for mark in cell.zerowidth().unwrap_or_default() {
                out.push(style, *mark);
            }
        }

        out.trim_end();
        out
    }
}

/// Lines always fit an `i32`, the terminal is a few hundred tall.
fn screen_line(line: usize) -> Line {
    Line(i32::try_from(line).unwrap_or(0_i32))
}

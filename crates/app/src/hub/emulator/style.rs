use core::ops::{BitOr, BitOrAssign};

use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};

const CELL_FLAGS: [(Flags, Attrs); 6] = [
    (Flags::BOLD, Attrs::BOLD),
    (Flags::ITALIC, Attrs::ITALIC),
    (Flags::ALL_UNDERLINES, Attrs::UNDERLINE),
    (Flags::INVERSE, Attrs::INVERSE),
    (Flags::HIDDEN, Attrs::HIDDEN),
    (Flags::STRIKEOUT, Attrs::STRIKEOUT),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Colour {
    #[default]
    Default,
    /// One of the 16 theme colours, 8 to 15 being the bright ones.
    Ansi(u8),
    Indexed(u8),
    Rgb(u8, u8, u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Attrs(u8);

impl Attrs {
    pub const BOLD: Self = Self(0b0001);
    pub const FAINT: Self = Self(0b0010);
    pub const ITALIC: Self = Self(0b0100);
    pub const UNDERLINE: Self = Self(0b1000);
    pub const INVERSE: Self = Self(0b0001_0000);
    pub const HIDDEN: Self = Self(0b0010_0000);
    pub const STRIKEOUT: Self = Self(0b0100_0000);

    #[must_use = "the check has no other effect"]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Style {
    pub fg: Colour,
    pub bg: Colour,
    pub attrs: Attrs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub style: Style,
    pub text: String,
}

/// One screen row as runs of equal style, compared whole by the console diff.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row(Vec<Span>);

#[derive(Debug, Clone, Copy)]
struct Tone {
    colour: Colour,
    dim: bool,
}

impl Tone {
    const fn plain(colour: Colour) -> Self {
        Self { colour, dim: false }
    }

    const fn dim(colour: Colour) -> Self {
        Self { colour, dim: true }
    }

    const fn named(color: NamedColor) -> Self {
        use NamedColor::{
            Background, Black, Blue, BrightBlack, BrightBlue, BrightCyan, BrightForeground,
            BrightGreen, BrightMagenta, BrightRed, BrightWhite, BrightYellow, Cursor, Cyan,
            DimBlack, DimBlue, DimCyan, DimForeground, DimGreen, DimMagenta, DimRed, DimWhite,
            DimYellow, Foreground, Green, Magenta, Red, White, Yellow,
        };

        match color {
            Black => Self::plain(Colour::Ansi(0)),
            Red => Self::plain(Colour::Ansi(1)),
            Green => Self::plain(Colour::Ansi(2)),
            Yellow => Self::plain(Colour::Ansi(3)),
            Blue => Self::plain(Colour::Ansi(4)),
            Magenta => Self::plain(Colour::Ansi(5)),
            Cyan => Self::plain(Colour::Ansi(6)),
            White => Self::plain(Colour::Ansi(7)),
            BrightBlack => Self::plain(Colour::Ansi(8)),
            BrightRed => Self::plain(Colour::Ansi(9)),
            BrightGreen => Self::plain(Colour::Ansi(10)),
            BrightYellow => Self::plain(Colour::Ansi(11)),
            BrightBlue => Self::plain(Colour::Ansi(12)),
            BrightMagenta => Self::plain(Colour::Ansi(13)),
            BrightCyan => Self::plain(Colour::Ansi(14)),
            BrightWhite => Self::plain(Colour::Ansi(15)),
            DimBlack => Self::dim(Colour::Ansi(0)),
            DimRed => Self::dim(Colour::Ansi(1)),
            DimGreen => Self::dim(Colour::Ansi(2)),
            DimYellow => Self::dim(Colour::Ansi(3)),
            DimBlue => Self::dim(Colour::Ansi(4)),
            DimMagenta => Self::dim(Colour::Ansi(5)),
            DimCyan => Self::dim(Colour::Ansi(6)),
            DimWhite => Self::dim(Colour::Ansi(7)),
            Foreground | BrightForeground | Background | Cursor => Self::plain(Colour::Default),
            DimForeground => Self::dim(Colour::Default),
        }
    }
}

impl From<Color> for Tone {
    fn from(color: Color) -> Self {
        match color {
            Color::Named(named) => Self::named(named),
            Color::Indexed(index) => Self::plain(Colour::Indexed(index)),
            Color::Spec(Rgb {
                r: red,
                g: green,
                b: blue,
            }) => Self::plain(Colour::Rgb(red, green, blue)),
        }
    }
}

impl BitOr for Attrs {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for Attrs {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl From<&Cell> for Style {
    fn from(cell: &Cell) -> Self {
        let foreground = Tone::from(cell.fg);
        let background = Tone::from(cell.bg);
        let flags = cell.flags;
        let faint = foreground.dim || background.dim || flags.contains(Flags::DIM);

        let mut attrs = if faint {
            Attrs::FAINT
        } else {
            Attrs::default()
        };

        for (flag, attr) in CELL_FLAGS {
            if flags.intersects(flag) {
                attrs |= attr;
            }
        }

        Self {
            fg: foreground.colour,
            bg: background.colour,
            attrs,
        }
    }
}

impl Row {
    pub fn spans(&self) -> &[Span] {
        &self.0
    }

    #[must_use = "the check has no other effect"]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use = "the text is the only result"]
    pub fn text(&self) -> String {
        self.0.iter().map(|span| span.text.as_str()).collect()
    }

    pub(super) fn push(&mut self, style: Style, ch: char) {
        match self.0.last_mut() {
            Some(span) if span.style == style => span.text.push(ch),
            Some(_) | None => self.0.push(Span {
                style,
                text: ch.to_string(),
            }),
        }
    }

    pub(super) fn trim_end(&mut self) {
        while let Some(span) = self.0.last_mut() {
            let kept = span.text.trim_end_matches(' ').len();
            span.text.truncate(kept);

            if !span.text.is_empty() {
                break;
            }

            self.0.pop();
        }
    }
}

impl From<Vec<Span>> for Row {
    fn from(spans: Vec<Span>) -> Self {
        Self(spans)
    }
}

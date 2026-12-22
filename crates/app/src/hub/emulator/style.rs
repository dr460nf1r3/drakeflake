use std::fmt::Write as _;

use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};

const BOLD: u8 = 0b0001;
const FAINT: u8 = 0b0010;
const ITALIC: u8 = 0b0100;
const UNDERLINE: u8 = 0b1000;
const INVERSE: u8 = 0b0001_0000;
const HIDDEN: u8 = 0b0010_0000;
const STRIKEOUT: u8 = 0b0100_0000;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Slot {
    #[default]
    Default,
    Ansi(u8),
    Indexed(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Style {
    fg: Slot,
    bg: Slot,
    attrs: u8,
}

#[derive(Clone, Copy)]
struct Tone {
    slot: Slot,
    dim: bool,
}

impl Tone {
    const fn plain(slot: Slot) -> Self {
        Self { slot, dim: false }
    }

    const fn dim(slot: Slot) -> Self {
        Self { slot, dim: true }
    }
}

impl Slot {
    const fn named(color: NamedColor) -> Tone {
        use NamedColor::{
            Background, Black, Blue, BrightBlack, BrightBlue, BrightCyan, BrightForeground,
            BrightGreen, BrightMagenta, BrightRed, BrightWhite, BrightYellow, Cursor, Cyan,
            DimBlack, DimBlue, DimCyan, DimForeground, DimGreen, DimMagenta, DimRed, DimWhite,
            DimYellow, Foreground, Green, Magenta, Red, White, Yellow,
        };

        match color {
            Black => Tone::plain(Self::Ansi(0)),
            Red => Tone::plain(Self::Ansi(1)),
            Green => Tone::plain(Self::Ansi(2)),
            Yellow => Tone::plain(Self::Ansi(3)),
            Blue => Tone::plain(Self::Ansi(4)),
            Magenta => Tone::plain(Self::Ansi(5)),
            Cyan => Tone::plain(Self::Ansi(6)),
            White => Tone::plain(Self::Ansi(7)),
            BrightBlack => Tone::plain(Self::Ansi(8)),
            BrightRed => Tone::plain(Self::Ansi(9)),
            BrightGreen => Tone::plain(Self::Ansi(10)),
            BrightYellow => Tone::plain(Self::Ansi(11)),
            BrightBlue => Tone::plain(Self::Ansi(12)),
            BrightMagenta => Tone::plain(Self::Ansi(13)),
            BrightCyan => Tone::plain(Self::Ansi(14)),
            BrightWhite => Tone::plain(Self::Ansi(15)),
            DimBlack => Tone::dim(Self::Ansi(0)),
            DimRed => Tone::dim(Self::Ansi(1)),
            DimGreen => Tone::dim(Self::Ansi(2)),
            DimYellow => Tone::dim(Self::Ansi(3)),
            DimBlue => Tone::dim(Self::Ansi(4)),
            DimMagenta => Tone::dim(Self::Ansi(5)),
            DimCyan => Tone::dim(Self::Ansi(6)),
            DimWhite => Tone::dim(Self::Ansi(7)),
            Foreground | BrightForeground | Background | Cursor => Tone::plain(Self::Default),
            DimForeground => Tone::dim(Self::Default),
        }
    }
}

impl Style {
    pub(super) const fn of(cell: &Cell) -> Self {
        const fn slot(color: Color) -> Tone {
            match color {
                Color::Named(named) => Slot::named(named),
                Color::Indexed(index) => Tone::plain(Slot::Indexed(index)),
                Color::Spec(Rgb {
                    r: red,
                    g: green,
                    b: blue,
                }) => Tone::plain(Slot::Rgb(red, green, blue)),
            }
        }

        let foreground = slot(cell.fg);
        let background = slot(cell.bg);
        let flags = cell.flags;
        let mut attrs = 0;

        if flags.contains(Flags::BOLD) {
            attrs |= BOLD;
        }

        if foreground.dim || background.dim || flags.contains(Flags::DIM) {
            attrs |= FAINT;
        }

        if flags.contains(Flags::ITALIC) {
            attrs |= ITALIC;
        }

        if flags.intersects(Flags::ALL_UNDERLINES) {
            attrs |= UNDERLINE;
        }

        if flags.contains(Flags::INVERSE) {
            attrs |= INVERSE;
        }

        if flags.contains(Flags::HIDDEN) {
            attrs |= HIDDEN;
        }

        if flags.contains(Flags::STRIKEOUT) {
            attrs |= STRIKEOUT;
        }

        Self {
            fg: foreground.slot,
            bg: background.slot,
            attrs,
        }
    }

    pub(super) fn push_sgr(self, out: &mut String) {
        if self == Self::default() {
            return;
        }

        let mut params: Vec<u32> = Vec::new();

        if self.attrs & BOLD != 0 {
            params.push(1);
        }

        if self.attrs & FAINT != 0 {
            params.push(2);
        }

        if self.attrs & ITALIC != 0 {
            params.push(3);
        }

        if self.attrs & UNDERLINE != 0 {
            params.push(4);
        }

        if self.attrs & INVERSE != 0 {
            params.push(7);
        }

        if self.attrs & HIDDEN != 0 {
            params.push(8);
        }

        if self.attrs & STRIKEOUT != 0 {
            params.push(9);
        }

        push_slot(&mut params, self.fg, Ground::Fore);
        push_slot(&mut params, self.bg, Ground::Back);

        out.push_str("\x1b[");

        for (index, param) in params.iter().enumerate() {
            let separator = if index == 0 { "" } else { ";" };
            write!(out, "{separator}{param}").ok();
        }

        out.push('m');
    }
}

#[derive(Debug, Clone, Copy)]
enum Ground {
    Fore,
    Back,
}

impl Ground {
    /// The SGR codes of colours 0 to 7, of colours 8 to 15, and of an extended colour.
    const fn codes(self) -> (u32, u32, u32) {
        match self {
            Self::Fore => (30, 90, 38),
            Self::Back => (40, 100, 48),
        }
    }
}

fn push_slot(params: &mut Vec<u32>, slot: Slot, ground: Ground) {
    let (base, bright, extended) = ground.codes();

    match slot {
        Slot::Default => {}
        Slot::Ansi(n) => params.push(if n < 8 {
            base + u32::from(n)
        } else {
            bright + u32::from(n - 8)
        }),
        Slot::Indexed(index) => params.extend([extended, 5, u32::from(index)]),
        Slot::Rgb(red, green, blue) => {
            params.extend([
                extended,
                2,
                u32::from(red),
                u32::from(green),
                u32::from(blue),
            ]);
        }
    }
}

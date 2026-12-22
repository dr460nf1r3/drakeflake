use core::fmt::Write as _;

use crate::hub::emulator::{Attrs, Colour, Row, Style};

const COLORS: [Rgb; 8] = [
    Rgb(0x7f, 0x8c, 0x8d),
    Rgb(0xda, 0x44, 0x53),
    Rgb(0x27, 0xae, 0x60),
    Rgb(0xc9, 0xa2, 0x27),
    Rgb(0x3d, 0xae, 0xe9),
    Rgb(0x9b, 0x59, 0xb6),
    Rgb(0x16, 0xa0, 0x85),
    Rgb(0x95, 0xa5, 0xa6),
];
const TEXT: u8 = 7;
const BACKGROUND: usize = 8;
const FALLBACK_BACKGROUND: Rgb = Rgb(0x23, 0x26, 0x29);
const DECORATIONS: [(Attrs, &str); 4] = [
    (Attrs::BOLD, "b"),
    (Attrs::ITALIC, "i"),
    (Attrs::UNDERLINE, "u"),
    (Attrs::STRIKEOUT, "s"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rgb(u8, u8, u8);

/// The palette from QML: the 8 theme colours, the theme text colour, then the background.
struct Theme<'a>(&'a [String]);

/// What one span looks like once inverse and faint are resolved.
struct Look {
    fg: Option<Rgb>,
    bg: Option<Rgb>,
    attrs: Attrs,
}

impl Rgb {
    fn parse(color: &str) -> Option<Self> {
        let digits = color.strip_prefix('#')?;
        let nibbles: Vec<u8> = digits
            .chars()
            .map(|digit| u8::try_from(digit.to_digit(16)?).ok())
            .collect::<Option<_>>()?;

        match *nibbles.as_slice() {
            [red, green, blue] => Some(Self(red * 17, green * 17, blue * 17)),
            [red_high, red, green_high, green, blue_high, blue] => Some(Self(
                red_high * 16 + red,
                green_high * 16 + green,
                blue_high * 16 + blue,
            )),
            _ => None,
        }
    }

    /// The xterm 6x6x6 cube from 16 and the grey ramp from 232, nothing for the 16 basic colours.
    fn indexed(index: u8) -> Option<Self> {
        const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

        if let Some(step) = index.checked_sub(232) {
            let grey = step * 10 + 8;
            return Some(Self(grey, grey, grey));
        }

        let cube = index.checked_sub(16)?;
        let level = |value: u8| LEVELS.get(usize::from(value % 6)).copied();
        Some(Self(level(cube / 36)?, level(cube / 6)?, level(cube)?))
    }

    const fn halfway_to(self, other: Self) -> Self {
        Self(
            self.0.midpoint(other.0),
            self.1.midpoint(other.1),
            self.2.midpoint(other.2),
        )
    }

    fn write_hex(self, out: &mut String) {
        let Self(red, green, blue) = self;
        write!(out, "#{red:02x}{green:02x}{blue:02x}").ok();
    }
}

impl Theme<'_> {
    fn entry(&self, index: usize) -> Option<Rgb> {
        Rgb::parse(self.0.get(index)?)
    }

    /// The 8 theme colours stand for the 16 basic ones, the rest of the 256 keep their xterm value.
    fn colour(&self, colour: Colour) -> Option<Rgb> {
        match colour {
            Colour::Default => None,
            Colour::Ansi(index) => Some(self.ansi(index)),
            Colour::Indexed(index) => Some(Rgb::indexed(index).unwrap_or_else(|| self.ansi(index))),
            Colour::Rgb(red, green, blue) => Some(Rgb(red, green, blue)),
        }
    }

    fn ansi(&self, index: u8) -> Rgb {
        let index = usize::from(index) % COLORS.len();
        self.entry(index)
            .or_else(|| COLORS.get(index).copied())
            .unwrap_or(FALLBACK_BACKGROUND)
    }

    fn text(&self) -> Rgb {
        self.ansi(TEXT)
    }

    fn background(&self) -> Rgb {
        self.entry(BACKGROUND).unwrap_or(FALLBACK_BACKGROUND)
    }
}

impl Look {
    fn of(style: Style, theme: &Theme<'_>) -> Self {
        let (fg, bg) = (theme.colour(style.fg), theme.colour(style.bg));
        let (fg, bg) = if style.attrs.contains(Attrs::INVERSE) {
            (
                Some(bg.unwrap_or_else(|| theme.background())),
                Some(fg.unwrap_or_else(|| theme.text())),
            )
        } else {
            (fg, bg)
        };

        // Qt rich text has no opacity, so faint text is drawn halfway to its background.
        let fg = if style.attrs.contains(Attrs::FAINT) {
            let behind = bg.unwrap_or_else(|| theme.background());
            Some(fg.unwrap_or_else(|| theme.text()).halfway_to(behind))
        } else {
            fg
        };

        Self {
            fg,
            bg,
            attrs: style.attrs,
        }
    }

    fn tags(&self) -> impl DoubleEndedIterator<Item = &'static str> + Clone + '_ {
        DECORATIONS
            .into_iter()
            .filter(|&(attr, _)| self.attrs.contains(attr))
            .map(|(_, tag)| tag)
    }

    fn open(&self, out: &mut String) {
        if let Some(bg) = self.bg {
            out.push_str("<span style=\"background-color:");
            bg.write_hex(out);
            out.push_str("\">");
        }

        if let Some(fg) = self.fg {
            out.push_str("<font color=\"");
            fg.write_hex(out);
            out.push_str("\">");
        }

        for tag in self.tags() {
            out.push('<');
            out.push_str(tag);
            out.push('>');
        }
    }

    fn close(&self, out: &mut String) {
        for tag in self.tags().rev() {
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }

        if self.fg.is_some() {
            out.push_str("</font>");
        }

        if self.bg.is_some() {
            out.push_str("</span>");
        }
    }
}

/// Rich text, not styled text: only rich text draws a background colour.
pub(super) fn row_to_html(row: &Row, palette: &[String]) -> String {
    let theme = Theme(palette);
    let mut out = String::new();

    for span in row.spans() {
        let look = Look::of(span.style, &theme);
        look.open(&mut out);

        if span.style.attrs.contains(Attrs::HIDDEN) {
            hide(&span.text, &mut out);
        } else {
            escape(&span.text, &mut out);
        }

        look.close(&mut out);
    }

    out
}

fn escape(text: &str, out: &mut String) {
    for ch in text.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            ' ' => out.push_str("&nbsp;"),
            _ if ch.is_control() => {}
            _ => out.push(ch),
        }
    }
}

fn hide(text: &str, out: &mut String) {
    for _ in text.chars().filter(|ch| !ch.is_control()) {
        out.push_str("&nbsp;");
    }
}

#[cfg(test)]
mod tests;

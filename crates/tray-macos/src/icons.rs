use core::fmt;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use tray_icon::Icon;

#[derive(Debug)]
enum DecodeError {
    Read(std::io::Error),
    Png(png::DecodingError),
    TooLarge,
    Format {
        depth: png::BitDepth,
        color: png::ColorType,
    },
    Icon(tray_icon::BadIcon),
}

pub struct Icons {
    pub normal: Option<Icon>,
    pub update: Option<Icon>,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => error.fmt(f),
            Self::Png(error) => error.fmt(f),
            Self::TooLarge => f.write_str("the image is too large"),
            Self::Format { depth, color } => write!(
                f,
                "expected 8-bit RGBA, found {}-bit {}",
                bits(*depth),
                color_name(*color)
            ),
            Self::Icon(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            Self::Png(error) => Some(error),
            Self::Icon(error) => Some(error),
            Self::TooLarge | Self::Format { depth: _, color: _ } => None,
        }
    }
}

impl Icons {
    pub fn load() -> Self {
        let dir = icon_dir();
        let load = |name: &str| {
            let file = dir.as_deref()?.join(name);
            decode(&file)
                .inspect_err(|error| {
                    drakeflake_log::warn!("menu bar icon {}: {error}", file.display());
                })
                .ok()
        };

        Self {
            normal: load("drakeflake-tray.png"),
            update: load("drakeflake-tray-update.png"),
        }
    }
}

fn icon_dir() -> Option<PathBuf> {
    drakeflake_tray_core::icon_dir("share/drakeflake/tray").filter(|dir| dir.is_dir())
}

fn decode(file: &Path) -> Result<Icon, DecodeError> {
    let data = std::fs::read(file).map_err(DecodeError::Read)?;
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(DecodeError::Png)?;
    let size = reader.output_buffer_size().ok_or(DecodeError::TooLarge)?;

    let mut rgba = vec![0; size];
    let frame = reader.next_frame(&mut rgba).map_err(DecodeError::Png)?;

    if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
        return Err(DecodeError::Format {
            depth: frame.bit_depth,
            color: frame.color_type,
        });
    }

    rgba.truncate(frame.buffer_size());

    Icon::from_rgba(rgba, frame.width, frame.height).map_err(DecodeError::Icon)
}

const fn bits(depth: png::BitDepth) -> u8 {
    match depth {
        png::BitDepth::One => 1,
        png::BitDepth::Two => 2,
        png::BitDepth::Four => 4,
        png::BitDepth::Eight => 8,
        png::BitDepth::Sixteen => 16,
    }
}

const fn color_name(color: png::ColorType) -> &'static str {
    match color {
        png::ColorType::Grayscale => "grayscale",
        png::ColorType::Rgb => "RGB",
        png::ColorType::Indexed => "indexed",
        png::ColorType::GrayscaleAlpha => "grayscale with alpha",
        png::ColorType::Rgba => "RGBA",
    }
}

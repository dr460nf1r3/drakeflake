use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt as _;
use std::path::{Path, PathBuf};

use crate::error::ScanError;

pub const MOUNT_TABLE: &str = "/proc/self/mountinfo";

/// The file system type and the device of one mount, as the mount table names them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountSource {
    pub kind: String,
    pub device: String,
}

pub fn mount_points() -> Result<Vec<PathBuf>, ScanError> {
    fs::read(MOUNT_TABLE)
        .map(|text| parse_mountinfo(&text))
        .map_err(ScanError::MountTable)
}

#[must_use = "only parses the text"]
pub fn parse_mountinfo(text: &[u8]) -> Vec<PathBuf> {
    text.split(|byte| *byte == b'\n')
        .filter_map(|line| line.split(|byte| *byte == b' ').nth(4))
        .map(mount_point)
        .collect()
}

#[must_use = "only parses the text"]
pub fn mount_source(text: &str, point: &Path) -> Option<MountSource> {
    text.lines()
        .filter(|line| {
            line.split(' ')
                .nth(4)
                .is_some_and(|field| mount_point(field.as_bytes()).as_path() == point)
        })
        .rev()
        .find_map(|line| {
            let (_, rest) = line.split_once(" - ")?;
            let mut fields = rest.split(' ');
            Some(MountSource {
                kind: lossy(fields.next()?),
                device: lossy(fields.next()?),
            })
        })
}

pub fn root_file_system() -> Result<Option<String>, ScanError> {
    root_mount().map(|source| source.map(|source| source.kind))
}

pub fn root_mount() -> Result<Option<MountSource>, ScanError> {
    let text = fs::read(MOUNT_TABLE).map_err(ScanError::MountTable)?;
    let text = String::from_utf8_lossy(&text);

    Ok(mount_source(&text, Path::new("/")))
}

fn mount_point(field: &[u8]) -> PathBuf {
    PathBuf::from(OsString::from_vec(unescape(field)))
}

fn lossy(field: &str) -> String {
    String::from_utf8_lossy(&unescape(field.as_bytes())).into_owned()
}

fn unescape(field: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(field.len());
    let mut rest = field;

    while let Some((&byte, tail)) = rest.split_first() {
        let code = tail
            .first_chunk::<3>()
            .copied()
            .filter(|_| byte == b'\\')
            .and_then(octal);

        if let Some(code) = code {
            out.push(code);
            rest = tail.get(3..).unwrap_or_default();
        } else {
            out.push(byte);
            rest = tail;
        }
    }

    out
}

/// Digit by digit because `from_str_radix` also accepts a leading `+`.
fn octal(digits: [u8; 3]) -> Option<u8> {
    digits.into_iter().try_fold(0_u8, |code, digit| {
        let value = digit.checked_sub(b'0').filter(|value| *value < 8)?;
        code.checked_mul(8)?.checked_add(value)
    })
}

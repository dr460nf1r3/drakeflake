use std::ffi::{OsStr, OsString};

use drakeflake_render::shell_word;

pub(super) fn arg(value: impl Into<OsString>) -> OsString {
    value.into()
}

pub(super) fn echo(program: &OsStr, args: &[OsString]) -> String {
    args.iter().fold(
        format!("$ {}", shell_word(&program.to_string_lossy())),
        |mut line, arg| {
            line.push(' ');
            line.push_str(&shell_word(&arg.to_string_lossy()));
            line
        },
    )
}

#[cfg(test)]
mod tests;

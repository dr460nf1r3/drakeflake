use core::fmt::Write as _;
use core::time::Duration;
use std::path::Path;

/// colmena passes this file to `ssh -F` for every node. It is the only hook for ssh options.
pub const SSH_CONFIG_ENV: &str = "SSH_CONFIG_FILE";
const ALIVE_INTERVAL_SECONDS: u64 = 5;
const ALIVE_COUNT: u64 = 2;
/// `-F` replaces both of these, so the written file includes them to keep host aliases and keys.
const DEFAULT_CONFIGS: [&str; 2] = ["~/.ssh/config", "/etc/ssh/ssh_config"];

/// The file colmena's ssh reads during a status check. ssh takes the first value it sees, so the
/// timeouts come before the included configs and win over theirs.
#[must_use = "the config text is only built"]
pub fn ssh_config(timeout: Duration, user_config: Option<&Path>) -> String {
    let mut text = format!(
        "# Written by DrakeFlake for the Fleet status check. It is replaced on every check.\n\
         ConnectTimeout {}\n\
         ServerAliveInterval {ALIVE_INTERVAL_SECONDS}\n\
         ServerAliveCountMax {ALIVE_COUNT}\n",
        timeout.as_secs().max(1)
    );

    let included = user_config
        .and_then(Path::to_str)
        .filter(|path| !path.is_empty() && !path.contains(['"', '\n', '\r']));

    match included {
        Some(path) => _ = writeln!(text, "Include \"{path}\""),
        None => {
            for path in DEFAULT_CONFIGS {
                _ = writeln!(text, "Include {path}");
            }
        }
    }

    text
}

/// colmena joins ssh options with spaces for `NIX_SSHOPTS`, so a path with whitespace would split.
#[must_use = "only checks the path"]
pub fn usable_config_path(path: &Path) -> bool {
    path.to_str()
        .is_some_and(|path| !path.is_empty() && !path.contains(char::is_whitespace))
}

#[cfg(test)]
mod tests;

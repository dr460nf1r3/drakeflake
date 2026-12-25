use std::process::Command;

use drakeflake_open::spawn_detached;

/// Links come from `flake.lock`, which is untrusted text, so only `http(s)` ones are opened.
pub fn open_link(url: &str) {
    if !is_web_link(url) {
        drakeflake_log::warn!("not opening {url:?}: only http(s) links are opened");
        return;
    }

    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };

    if let Err(error) = spawn_detached(Command::new(opener).arg(url)) {
        drakeflake_log::warn!("cannot start {opener}: {error}");
    }
}

fn is_web_link(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

#[cfg(test)]
mod tests;

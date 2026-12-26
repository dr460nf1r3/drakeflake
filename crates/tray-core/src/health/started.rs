use drakeflake_closure::OlderStart;

pub(super) fn note(start: &OlderStart) -> String {
    format!(
        "Generation {} was started, the default is {}",
        start.generation, start.default_generation
    )
}

/// Asks each user once about the same two systems, also after a restart of the tray.
pub(super) fn ask_once(start: &OlderStart, notify: &impl Fn(&str, &str)) {
    if start.was_asked() {
        return;
    }

    ask(start, notify);
    start.remember_asked();
}

fn ask(start: &OlderStart, notify: &impl Fn(&str, &str)) {
    notify(
        "An older generation was started",
        &format!(
            "This machine started generation {}, the default is {}. Open DrakeFlake → Generations to keep it or to undo the last save.",
            start.generation, start.default_generation
        ),
    );
}

#[cfg(test)]
mod tests;

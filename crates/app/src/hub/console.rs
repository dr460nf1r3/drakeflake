use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use drakeflake_evaluate::{Cache, Skipped};
use drakeflake_flake::{OnSkip, Skips};

use super::ids::ActivityId;
use super::steps::Evaluated;
use super::{ConsoleMsg, Mailboxes, SystemMsg, lock};

/// Ends its entry on drop, so an early return or a panic never leaves the status bar busy.
/// The entry has an id of its own, so a guard never removes the entry of another job.
#[must_use = "the activity ends when the guard is dropped"]
pub struct ActivityGuard<'a> {
    console: &'a Console,
    id: ActivityId,
    key: &'static str,
}

impl ActivityGuard<'_> {
    pub fn update(&self, text: impl Into<String>) {
        self.console
            .set_activity(self.id, self.key, Some(text.into()));
    }
}

impl Drop for ActivityGuard<'_> {
    fn drop(&mut self) {
        self.console.set_activity(self.id, self.key, None);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Progress<'a> {
    pub key: &'static str,
    pub label: &'a str,
}

#[derive(Default)]
struct Activities {
    next_id: ActivityId,
    shown: BTreeMap<ActivityId, String>,
}

pub struct Console {
    mail: Arc<Mailboxes>,
    activities: Mutex<Activities>,
}

impl Console {
    pub fn new(mail: Arc<Mailboxes>) -> Self {
        Self {
            mail,
            activities: Mutex::default(),
        }
    }

    pub fn log(&self, line: impl Into<String>) {
        self.line(log::Level::Info, line.into());
    }

    pub fn warn(&self, line: impl Into<String>) {
        self.line(log::Level::Warn, line.into());
    }

    pub fn error(&self, line: impl Into<String>) {
        self.line(log::Level::Error, line.into());
    }

    /// A line a background program printed. The log keeps it at debug, since builds print many.
    pub fn output(&self, line: &str) {
        log::debug!(target: "console", "{line}");
        self.mail
            .console
            .post(ConsoleMsg::Lines(vec![line.to_owned()]));
    }

    fn line(&self, level: log::Level, line: String) {
        log::log!(target: "console", level, "{line}");
        self.mail.console.post(ConsoleMsg::Lines(vec![line]));
    }

    pub fn activity(&self, key: &'static str, text: impl Into<String>) -> ActivityGuard<'_> {
        let id = {
            let mut activities = lock(&self.activities);
            activities.next_id = activities.next_id.next();
            activities.next_id
        };

        self.set_activity(id, key, Some(text.into()));
        ActivityGuard {
            console: self,
            id,
            key,
        }
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "posting under the lock keeps the snapshots in order"
    )]
    fn set_activity(&self, id: ActivityId, key: &'static str, text: Option<String>) {
        let mut activities = lock(&self.activities);

        if let Some(text) = text {
            log::debug!(target: "activity", "{key}: {text}");
            activities.shown.insert(id, text);
        } else {
            log::debug!(target: "activity", "{key}: done");
            activities.shown.remove(&id);
        }

        let mut texts: Vec<String> = Vec::with_capacity(activities.shown.len());

        for shown in activities.shown.values() {
            if !texts.contains(shown) {
                texts.push(shown.clone());
            }
        }

        self.mail.system.post(SystemMsg::Activities(texts));
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "posting under the lock keeps the snapshots in order"
    )]
    pub fn clear_activities(&self) {
        let mut activities = lock(&self.activities);
        activities.shown.clear();
        self.mail.system.post(SystemMsg::Activities(Vec::new()));
    }

    pub fn with_progress<T>(
        &self,
        progress: Option<Progress<'_>>,
        run: impl FnOnce(OnSkip<'_>) -> T,
    ) -> T {
        let activity =
            progress.map(|shown| (self.activity(shown.key, shown.label.to_owned()), shown));

        let on_skip = |_: &str, count: usize| {
            if let Some((guard, shown)) = &activity {
                guard.update(format!("{} ({count} unreadable)", shown.label));
            }
        };

        run(&on_skip)
    }

    pub fn evaluate_skipping(
        &self,
        cache: &Cache,
        file: &str,
        progress: Option<Progress<'_>>,
        evaluate: impl FnOnce(&mut Skips<'_>) -> Evaluated,
    ) -> (Evaluated, Vec<Skipped>) {
        self.with_progress(progress, |on_skip| {
            drakeflake_evaluate::evaluate_skipping(cache, file, evaluate, on_skip)
        })
    }
}

#[cfg(test)]
mod tests;

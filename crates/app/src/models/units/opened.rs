use std::path::PathBuf;

use drakeflake_units::{Action, Cursor, Cut, Entries, Journal, Manager, Shown, UnitsError, capped};
use serde_json::{Value, json};

use super::rows::key_text;
use crate::hub::Unanswered;
use crate::hub::units::{LogUse, Origin, UnitKey, Watched};

/// The unit whose details are open.
pub struct Opened {
    pub key: UnitKey,
    pub origin: Option<Origin>,
    pub shown: Option<Shown>,
    pub error: String,
    pub log: Option<Log>,
}

#[derive(Default)]
pub struct Log {
    state: LogState,
    text: String,
    cut: Cut,
    cursor: Option<Cursor>,
}

#[derive(Default)]
enum LogState {
    #[default]
    Reading,
    Ready,
    NoAccess,
    Failed(String),
}

impl Opened {
    pub const fn new(key: UnitKey) -> Self {
        Self {
            key,
            origin: None,
            shown: None,
            error: String::new(),
            log: None,
        }
    }

    pub const fn is_unread(&self) -> bool {
        self.shown.is_none()
    }

    pub fn fragment(&self) -> Option<PathBuf> {
        self.shown.as_ref()?.fragment.clone()
    }

    pub fn want_log(&mut self) {
        self.log = Some(Log::default());
    }

    pub fn question(&self) -> (UnitKey, LogUse, Option<Cursor>) {
        let (log, cursor) = self.log.as_ref().map_or((LogUse::Skip, None), |open| {
            (LogUse::Read, open.cursor.clone())
        });

        (self.key.clone(), log, cursor)
    }

    pub fn take(&mut self, answer: Result<Watched, Unanswered<UnitsError>>) {
        match answer {
            Ok(Watched { shown, log }) => {
                self.shown = Some(shown);
                self.error.clear();

                if let (Some(open), Some(read)) = (&mut self.log, log) {
                    open.take(read);
                }
            }
            Err(error) => self.error = error.to_string(),
        }
    }

    pub fn to_json(&self) -> Value {
        let actions: Vec<&str> = self
            .shown
            .iter()
            .flat_map(|shown| {
                Action::ALL
                    .into_iter()
                    .filter(|action| shown.allows(*action))
            })
            .map(Action::verb)
            .collect();

        let empty = Shown::default();
        let shown = self.shown.as_ref().unwrap_or(&empty);

        json!({
            "key": key_text(&self.key),
            "unit": self.key.name.as_str(),
            "of_user": self.key.manager == Manager::User,
            "known": self.shown.is_some(),
            "load": shown.load,
            "active": shown.active,
            "sub": shown.sub,
            "result": shown.result,
            "restarts": shown.restarts,
            "actions": actions,
            "disruptive": self.key.name.is_disruptive(),
            "error": self.error,
            "origin": self.origin,
        })
    }

    pub fn log_json(&self) -> Value {
        let Some(log) = &self.log else {
            return json!({});
        };

        let (state, error) = match &log.state {
            LogState::Reading => ("reading", ""),
            LogState::Ready => ("ready", ""),
            LogState::NoAccess => ("no_access", ""),
            LogState::Failed(error) => ("failed", error.as_str()),
        };

        json!({
            "state": state,
            "error": error,
            "text": log.text,
            "cut": log.cut == Cut::AtLimit,
        })
    }
}

impl Log {
    fn take(&mut self, read: Result<Journal, UnitsError>) {
        self.state = match read {
            Ok(Journal::Read(entries)) => {
                self.append(entries);
                LogState::Ready
            }
            Ok(Journal::NoAccess) => LogState::NoAccess,
            Err(error) => LogState::Failed(error.to_string()),
        };
    }

    fn append(&mut self, entries: Entries) {
        if entries.cursor.is_some() {
            self.cursor = entries.cursor;
        }

        if !self.text.is_empty() && !entries.text.is_empty() {
            self.text.push('\n');
        }

        self.text.push_str(&entries.text);

        let (kept, cut) = capped(&self.text);

        if cut == Cut::AtLimit || entries.cut == Cut::AtLimit {
            self.cut = Cut::AtLimit;
            self.text = kept.to_owned();
        }
    }
}

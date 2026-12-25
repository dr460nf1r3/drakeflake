use core::fmt;
use std::sync::Arc;

use drakeflake_evaluate::EvaluateError;
use drakeflake_render::PackageAttr;
use drakeflake_store::{Package, PackageIndex};
use qtbridge::{QListModelBase as _, QModelItem};

use super::PackageModel;
use crate::hub::{CommandLookupError, PackagesMsg, Unanswered, commands};
use crate::models::vec_model::match_rows;
use crate::models::{PAGE_SIZE, TopResult, one_line, replace_rows};

const DESCRIPTION_WIDTH: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, QModelItem, serde::Serialize)]
pub struct PackageRow {
    pub attr: String,
    pub version: String,
    pub description: String,
    pub installed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refresh {
    Nothing,
    Search,
}

impl Refresh {
    #[must_use = "only picks the variant"]
    pub const fn when(search: bool) -> Self {
        if search { Self::Search } else { Self::Nothing }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum CommandSearch {
    #[default]
    Off,
    Idle,
    Searching,
    Downloading,
    Found(Vec<PackageAttr>),
    /// With the reason when a download failed.
    MissingIndex(String),
    Error(String),
}

impl fmt::Display for CommandSearch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Off | Self::Idle | Self::Found(_) => "",
            Self::Searching => "searching",
            Self::Downloading => "downloading",
            Self::MissingIndex(_) => "missing-index",
            Self::Error(_) => "error",
        })
    }
}

impl CommandSearch {
    #[must_use = "the mode is only read"]
    pub const fn is_on(&self) -> bool {
        !matches!(self, Self::Off)
    }

    #[must_use = "the message is only read"]
    pub fn error(&self) -> &str {
        match self {
            Self::Error(message) | Self::MissingIndex(message) => message,
            Self::Off | Self::Idle | Self::Searching | Self::Downloading | Self::Found(_) => "",
        }
    }
}

impl PackageModel {
    fn row_for(&self, info: &Package) -> PackageRow {
        PackageRow {
            attr: info.attr.to_string(),
            version: info.version.clone(),
            description: one_line(&info.description, DESCRIPTION_WIDTH),
            installed: self.is_installed(&info.attr),
        }
    }

    pub(super) fn active(&self) -> Arc<PackageIndex> {
        self.set.as_ref().map_or_else(
            || Arc::clone(&self.index),
            |set| self.set_indexes.get(set).cloned().unwrap_or_default(),
        )
    }

    pub(super) fn top_matches(&self, query: &str, count: usize) -> TopResult<PackageRow> {
        if query.is_empty() {
            return TopResult::empty();
        }

        let matches = self.index.search(query);
        let rows = match_rows(&matches, 0, count, |position| {
            self.index.entry(position).map(|info| self.row_for(info))
        });

        TopResult {
            total: matches.len(),
            rows,
        }
    }

    pub(super) fn page(&self, skip: usize) -> Vec<PackageRow> {
        let index = self.active();

        match_rows(&self.matches, skip, PAGE_SIZE, |position| {
            index.entry(position).map(|info| self.row_for(info))
        })
    }

    pub(super) fn refresh(&mut self) {
        let index = self.active();
        let started = std::time::Instant::now();

        let mut matches = match &self.command {
            CommandSearch::Off => index.search(&self.query),
            CommandSearch::Found(attrs) => attrs
                .iter()
                .filter_map(|attr| index.position(attr))
                .collect(),
            CommandSearch::Idle
            | CommandSearch::Searching
            | CommandSearch::Downloading
            | CommandSearch::MissingIndex(_)
            | CommandSearch::Error(_) => Vec::new(),
        };

        if self.only_installed {
            matches.retain(|hit| {
                index
                    .entry(*hit)
                    .is_some_and(|info| self.is_installed(&info.attr))
            });
        }

        self.matches = matches;

        log::debug!(
            "packages{}: {:?} matched {} of {} in {:?}",
            self.set
                .as_ref()
                .map(|set| format!(" ({set})"))
                .unwrap_or_default(),
            self.query,
            self.matches.len(),
            index.len(),
            started.elapsed()
        );
        let rows = self.page(0);
        replace_rows(self, rows);
        self.bump();
    }

    pub(super) fn refresh_installed(&mut self) {
        for position in 0..self.rows.len() {
            let Some(row) = self.rows.get(position) else {
                continue;
            };

            let installed = self.is_installed(&row.attr.as_str().into());
            if row.installed == installed {
                continue;
            }

            let updated = PackageRow {
                installed,
                ..row.clone()
            };

            self.set(position, updated);
        }
    }

    pub(super) fn handle(&mut self, message: PackagesMsg) -> Refresh {
        match message {
            PackagesMsg::Details { attr, result } => {
                self.pending.remove(&attr);
                self.details.insert(attr, result);
                Refresh::Nothing
            }
            PackagesMsg::Reset => {
                self.index = Arc::default();
                self.set = None;
                self.sets.clear();
                self.set_indexes.clear();
                self.set_error.clear();
                self.installed.clear();
                self.users.clear();
                self.problems.clear();
                self.details.clear();
                self.pending.clear();
                self.error.clear();
                Refresh::Search
            }
            PackagesMsg::Index(index) => {
                log::debug!("package index of {} packages", index.len());
                self.index = index;
                self.error.clear();
                Refresh::Search
            }
            PackagesMsg::IndexError(error) => {
                log::warn!("no package index: {error}");
                self.error = error;
                Refresh::Nothing
            }
            PackagesMsg::Sets(sets) => {
                self.sets = sets;
                Refresh::Nothing
            }
            PackagesMsg::Commands { command, result } => self.on_commands(&command, result),
            PackagesMsg::CommandIndex(result) => {
                match result {
                    Ok(()) => self.lookup_command(),
                    Err(error) => {
                        if matches!(
                            self.command,
                            CommandSearch::Downloading | CommandSearch::MissingIndex(_)
                        ) {
                            self.command = CommandSearch::MissingIndex(error);
                        }
                    }
                }

                Refresh::Nothing
            }
            PackagesMsg::SetIndex { set, result } => self.on_set_index(set, result),
            PackagesMsg::Installed(names) => {
                log::debug!("{} packages installed", names.len());
                self.installed = names;
                self.refresh_installed();
                Refresh::when(self.only_installed)
            }
            PackagesMsg::Users(users) => self.on_users(users),
            PackagesMsg::Problems(checked, found) => self.on_problems(&checked, found),
        }
    }

    fn on_set_index(
        &mut self,
        set: String,
        result: Result<Arc<PackageIndex>, Unanswered<EvaluateError>>,
    ) -> Refresh {
        match result {
            Ok(index) => {
                log::debug!("package set {set}: {} packages", index.len());
                let current = self.set.as_ref() == Some(&set);
                self.set_indexes.insert(set, index);
                Refresh::when(current)
            }
            Err(error) => {
                log::warn!("cannot index package set {set}: {error}");
                if self.set.as_ref() == Some(&set) {
                    self.set_error = error.to_string();
                }

                Refresh::Nothing
            }
        }
    }

    pub(super) fn on_commands(
        &mut self,
        command: &str,
        result: Result<Vec<PackageAttr>, CommandLookupError>,
    ) -> Refresh {
        if command == self.overview_command {
            self.overview_commands = match &result {
                Ok(attrs) => attrs.clone(),
                Err(error) => {
                    log::debug!("no overview commands for {command:?}: {error:?}");
                    Vec::new()
                }
            };
        }

        if !self.command.is_on() || command != self.query.trim() {
            return Refresh::Nothing;
        }

        match result {
            Ok(attrs) => self.command = CommandSearch::Found(attrs),
            Err(error) => {
                log::debug!("command lookup of {command:?} failed: {error:?}");
                self.command = match error {
                    CommandLookupError::MissingIndex => CommandSearch::MissingIndex(String::new()),
                    CommandLookupError::Failed(message) => CommandSearch::Error(message),
                    other @ (CommandLookupError::NotAProgramName | CommandLookupError::Run(_)) => {
                        CommandSearch::Error(other.to_string())
                    }
                };
            }
        }

        Refresh::Search
    }

    pub(super) fn lookup_command(&mut self) {
        if !self.command.is_on() {
            return;
        }

        if self.query.trim().is_empty() {
            self.command = CommandSearch::Idle;
        } else {
            self.command = CommandSearch::Searching;
            commands::find_command(&self.hub, self.query.trim().to_owned());
        }
    }
}

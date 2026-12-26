#[cfg(test)]
mod tests;

use std::path::PathBuf;

use qtbridge::qobject;
use serde_json::{Value, json};

use crate::tour_state::{self, Progress};

/// How far the user got in the first-run tour.
#[derive(Default)]
pub struct TourModel {
    file: Option<PathBuf>,
    progress: Progress,
}

impl TourModel {
    pub fn new() -> Self {
        tour_state::path().map_or_else(
            |err| {
                log::warn!("the tour is not remembered: {err}");
                Self::default()
            },
            Self::at,
        )
    }

    fn at(file: PathBuf) -> Self {
        Self {
            progress: tour_state::load_from(&file),
            file: Some(file),
        }
    }
}

#[qobject]
impl TourModel {
    qproperty!("progress", Read = progress, Notify = progress_changed);

    pub fn progress(&self) -> Value {
        json!(self.progress)
    }

    #[qsignal]
    fn progress_changed(&mut self);

    #[qslot]
    pub fn save(&mut self, progress: Value) {
        let progress = match serde_json::from_value::<Progress>(progress) {
            Ok(progress) => progress,
            Err(err) => {
                log::warn!("cannot read the progress of the tour: {err}");
                return;
            }
        };

        if progress == self.progress {
            return;
        }

        if let Some(file) = &self.file
            && let Err(err) = tour_state::save_to(&progress, file)
        {
            log::warn!("cannot save {}: {err}", file.display());
        }

        self.progress = progress;
        self.progress_changed();
    }
}

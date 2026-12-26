use drakeflake_flake::FlakeError;
use serde_json::{Value, json};

use crate::hub::Request;
use crate::hub::editor::Location;
use crate::hub::explain::{ExplainMsg, Explained};

/// Why the last run and the last load failed.
#[derive(Default)]
pub struct Explanations {
    run: Option<Box<Explained>>,
    load: Option<Box<Explained>>,
    pub(super) request: Request,
    traced: Traced,
}

#[derive(Debug, Default)]
enum Traced {
    #[default]
    Never,
    Places(Vec<Location>),
    Evaluates,
}

impl Traced {
    const fn state(&self) -> &'static str {
        match self {
            Self::Never => "",
            Self::Places(_) => "places",
            Self::Evaluates => "evaluates",
        }
    }

    fn places(&self) -> &[Location] {
        match self {
            Self::Places(places) => places,
            Self::Never | Self::Evaluates => &[],
        }
    }
}

impl Explanations {
    pub(super) fn handle(&mut self, message: ExplainMsg) {
        match message {
            ExplainMsg::Run(found) => {
                self.run = found;
                self.forget_trace();
            }
            ExplainMsg::Load(None) => {
                self.load = None;
                self.forget_trace();
            }
            // The steps of a load after the first failure mostly fail for the same reason.
            ExplainMsg::Load(Some(found)) => {
                self.load.get_or_insert(found);
            }
            ExplainMsg::Trace(reply) => {
                if let Some(found) = self.request.answer::<_, FlakeError>(reply) {
                    self.traced = found.map_or(Traced::Evaluates, Traced::Places);
                }
            }
        }
    }

    pub(super) fn forget_trace(&mut self) {
        self.request.reset();
        self.traced = Traced::Never;
    }

    #[must_use = "the JSON is only built"]
    pub fn json(&self) -> Value {
        json!({
            "run": self.run,
            "load": self.load,
            "trace": {
                "running": self.request.is_running(),
                "error": self.request.error(),
                "state": self.traced.state(),
                "places": self.traced.places(),
            },
        })
    }
}

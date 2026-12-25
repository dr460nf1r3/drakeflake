use std::sync::Arc;

use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::{FlakeHit, Hub, Request, SearchMsg, flake_search};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct SearchModel {
    hub: Arc<Hub>,
    query: String,
    request: Request,
    total: usize,
    hits: Vec<FlakeHit>,
}

impl SearchModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: SearchMsg) {
        match message {
            SearchMsg::Reset => {
                self.query.clear();
                self.request.reset();
                self.total = 0;
                self.hits.clear();
            }
            SearchMsg::Flake(reply) => {
                if let Some((total, hits)) = self.request.answer(reply) {
                    self.total = total;
                    self.hits = hits;
                }
            }
        }
    }
}

#[qobject]
impl SearchModel {
    qproperty!("flake_hits", Read = flake_hits, Notify = state_changed);
    qproperty!("searching", Read = searching, Notify = state_changed);

    pub fn flake_hits(&self) -> Value {
        let answered = if self.searching() { "" } else { &self.query };
        json!({ "query": answered, "total": self.total, "hits": self.hits })
    }

    pub const fn searching(&self) -> bool {
        self.request.is_running()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().search.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn search_flake(&mut self, query: String) {
        let query = query.trim().to_owned();

        if query == self.query {
            return;
        }

        self.query.clone_from(&query);
        self.request.reset();
        self.total = 0;
        self.hits.clear();

        if !query.is_empty() {
            self.request
                .ask((), flake_search::search_flake(&self.hub, query));
        }

        self.state_changed();
    }

    #[qslot]
    pub fn open_hit(&self, file: String, line: i32) {
        crate::hub::editor::open_and_report(&self.hub, file, line);
    }
}

#[cfg(test)]
mod tests;

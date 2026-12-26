//! The recipes for the loaded configuration, and the open one with its answers.

mod json;
mod loaded;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_recipes::{
    Choices, Form, Memory, Outcome, QuestionKind, Recipe, Record, reads, recipe,
};
use drakeflake_render::OptionName;
use loaded::Loaded;
use qtbridge::qobject;
use serde_json::Value;

use crate::hub::fleet::Reload;
use crate::hub::recipes::{self, RecipesMsg, Seen, Wanted};
use crate::hub::{ChangesMsg, Hub, Request};
use crate::models::vec_model::handle_all;

struct Open {
    recipe: &'static Recipe,
    choices: Choices,
    /// `None` until the configuration was read for it.
    seen: Option<Seen>,
}

#[derive(Default)]
pub struct RecipesModel {
    hub: Arc<Hub>,
    loaded: Loaded,
    memory: Memory,
    /// Of the loaded target, once `memory` is read from it.
    file: Option<PathBuf>,
    open: Option<Open>,
    request: Request,
    /// The recipe the changes list was asked to stage, with what to remember of it then.
    pending: Option<(&'static Recipe, Option<Record>)>,
    error: String,
    /// The recipes that fit the kind of the configuration. `null` until its options are known.
    list: Value,
    current: Value,
}

impl RecipesModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: RecipesMsg) {
        match message {
            RecipesMsg::Reset(reload) => {
                self.loaded = Loaded::default();
                self.request.reset();

                if let Some(open) = &mut self.open {
                    open.seen = None;
                }

                if reload == Reload::OtherFlake {
                    self.memory = Memory::default();
                    self.file = None;
                    self.open = None;
                    self.pending = None;
                    self.error.clear();
                }
            }
            RecipesMsg::Index(index) => {
                self.loaded.options = Some(index);
                self.loaded.flake = self
                    .hub
                    .target()
                    .and_then(|target| target.local_dir())
                    .map(|dir| dir.to_string_lossy().into_owned());
                self.remember();
                self.look();
            }
            RecipesMsg::HomeIndex(index) => {
                self.loaded.home = index;
                self.loaded.home_snapshot = None;
                self.look();
            }
            RecipesMsg::Snapshot(snapshot) => {
                self.loaded.snapshot = Some(snapshot);
                self.look();
            }
            RecipesMsg::HomeSnapshot(snapshot) => {
                self.loaded.home_snapshot = Some(snapshot);
                self.look();
            }
            RecipesMsg::Packages(index) => self.loaded.packages = index,
            RecipesMsg::Installed(names) => self.loaded.installed = names,
            RecipesMsg::Users(users) => {
                self.loaded.names = users.iter().map(|user| user.name.clone()).collect();
                self.loaded.users = users;
            }
            RecipesMsg::Changed(saved) => self.loaded.saved = *saved,
            RecipesMsg::Seen(reply) => {
                let seen = self.request.answer(reply);

                if let (Some(open), Some(seen)) = (&mut self.open, seen) {
                    open.seen = Some(seen);
                }
            }
            RecipesMsg::Staged(result) => self.settle(result),
        }
    }

    fn settle(&mut self, result: Result<(), String>) {
        let Some((recipe, record)) = self.pending.take() else {
            return;
        };

        match result {
            Ok(()) => {
                let forgotten = record.is_none();
                self.memory.put(&recipe.id, record);
                self.save();

                if forgotten && let Some(open) = &mut self.open {
                    open.choices = Choices::default();
                }
            }
            Err(error) => self.error = error,
        }
    }

    /// Reads what the recipes did for this target, once per target.
    fn remember(&mut self) {
        if self.file.is_some() {
            return;
        }

        if let Some(target) = self.hub.target() {
            let key = drakeflake_file::staged_key(&target.flake, target.host.as_str());
            self.file = Memory::file(&key);
            self.memory = self.file.as_deref().map(Memory::read).unwrap_or_default();
        }
    }

    fn save(&self) {
        let Some(file) = &self.file else {
            return;
        };

        if let Err(error) = self.memory.save(file) {
            self.hub.log_error(format!(
                "Cannot remember the recipe in {}: {error}",
                file.display()
            ));
        }
    }

    /// Asks for the present values of everything the open recipe could set.
    fn look(&mut self) {
        let user = self.hub.home_user();

        let (Some(open), Some(world)) = (
            &self.open,
            self.loaded.world(&self.hub, user.as_ref(), None),
        ) else {
            return;
        };

        let wanted = Wanted {
            options: reads(open.recipe, &world),
            unfree: open
                .recipe
                .unfree
                .iter()
                .map(|unfree| unfree.attr.clone())
                .collect(),
            secrets: open
                .recipe
                .questions
                .iter()
                .any(|question| question.kind == QuestionKind::Secret),
            snapshots: self.loaded.snapshots(),
        };

        self.request.ask((), recipes::look(&self.hub, wanted));
    }

    fn refresh(&mut self) {
        let user = self.hub.home_user();
        let plan = self.hub.staged_plan();
        let world = self.loaded.world(&self.hub, user.as_ref(), None);

        self.list = world.map_or(Value::Null, |world| {
            json::list(&world, &self.memory, &plan, &self.loaded.saved)
        });

        self.current = self.form().map_or(Value::Null, |(form, outcome)| {
            json::Shown {
                seen: self.open.as_ref().and_then(|open| open.seen.as_ref()),
                record: self.memory.get(&form.recipe.id),
                form: &form,
                outcome: outcome.as_ref(),
                loaded: &self.loaded,
                plan: &plan,
                home: user.as_ref(),
            }
            .json()
        });

        self.state_changed();
    }

    /// The outcome is `None` until the present values are known.
    fn form(&self) -> Option<(Form<'static>, Option<Outcome>)> {
        let open = self.open.as_ref()?;
        let user = self.hub.home_user();
        let world = self
            .loaded
            .world(&self.hub, user.as_ref(), open.seen.as_ref())?;

        let form = Form::new(open.recipe, &world, &open.choices);

        let outcome = open.seen.as_ref().map(|seen| {
            let plan = self.hub.staged_plan();
            let config = self.loaded.config(seen, &plan, user.as_ref());
            Outcome::new(&form, &open.choices, &config, &self.memory)
        });

        Some((form, outcome))
    }

    fn choose(&mut self, change: impl FnOnce(&mut Choices)) {
        if let Some(open) = &mut self.open {
            change(&mut open.choices);
        }

        self.error.clear();
        self.refresh();
    }
}

#[qobject]
impl RecipesModel {
    qproperty!("list", Read = list, Notify = state_changed);
    qproperty!("current", Read = current, Notify = state_changed);
    qproperty!("looking", Read = looking, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);

    pub fn list(&self) -> Value {
        self.list.clone()
    }

    pub fn current(&self) -> Value {
        self.current.clone()
    }

    pub const fn looking(&self) -> bool {
        self.request.is_running()
    }

    pub fn error(&self) -> String {
        if self.error.is_empty() {
            self.request.error()
        } else {
            self.error.clone()
        }
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().recipes.take();

        if handle_all(self, messages, Self::handle) {
            self.refresh();
        }
    }

    /// Opens a recipe with the answers of the last time.
    #[qslot]
    pub fn open(&mut self, id: String) {
        self.error.clear();
        self.open = recipe(&id).map(|recipe| Open {
            recipe,
            choices: self
                .memory
                .get(&id)
                .map(|record| record.choices.clone())
                .unwrap_or_default(),
            seen: None,
        });

        self.look();
        self.refresh();
    }

    #[qslot]
    pub fn close(&mut self) {
        self.request.reset();
        self.open = None;
        self.error.clear();
        self.refresh();
    }

    #[qslot]
    pub fn answer(&mut self, question: String, value: String) {
        self.choose(|choices| {
            choices.answers.insert(question, value);
        });
    }

    /// For whom the settings of one user are.
    #[qslot]
    pub fn choose_user(&mut self, user: String) {
        self.choose(|choices| choices.user = Some(user.into()));
    }

    /// Leaves the present value of an option, or takes that back.
    #[qslot]
    pub fn keep(&mut self, option: String, kept: bool) {
        self.choose(|choices| put(&mut choices.kept, option.into(), kept));
    }

    /// Turns off an option in the way of the recipe, or takes that back.
    #[qslot]
    pub fn turn_off(&mut self, option: String, off: bool) {
        self.choose(|choices| put(&mut choices.off, option.into(), off));
    }

    #[qslot]
    pub fn stage(&mut self) {
        let Some((form, Some(outcome))) = self.form() else {
            return;
        };

        self.error.clear();
        self.pending = Some((form.recipe, Some(outcome.record)));
        self.hub
            .mail()
            .changes
            .post(ChangesMsg::Recipe(outcome.bundle));
    }

    /// Stages the removal of what the open recipe set.
    #[qslot]
    pub fn remove(&mut self) {
        let Some(recipe) = self.open.as_ref().map(|open| open.recipe) else {
            return;
        };

        let bundle = Outcome::removal(&recipe.id, &self.hub.staged_plan(), &self.memory);

        self.error.clear();
        self.pending = Some((recipe, None));
        self.hub.mail().changes.post(ChangesMsg::Recipe(bundle));
    }

    #[qslot]
    pub fn tick(&mut self, step: String) {
        if let Some((form, outcome)) = self.form() {
            // Without anything to stage the recipe is done, so it counts as using its settings.
            let untouched = outcome
                .filter(|outcome| outcome.bundle.is_empty())
                .map(|outcome| outcome.record)
                .unwrap_or_default();

            self.memory.tick(&form.recipe.id, &step, untouched);
            self.save();
        }

        self.refresh();
    }

    #[qslot]
    pub fn retry(&mut self) {
        self.look();
        self.refresh();
    }
}

fn put(set: &mut std::collections::BTreeSet<OptionName>, option: OptionName, on: bool) {
    if on {
        set.insert(option);
    } else {
        set.remove(&option);
    }
}

#[cfg(test)]
mod tests;

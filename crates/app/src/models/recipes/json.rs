use drakeflake_recipes::{
    Asked, Choices, Form, Memory, Missing, Outcome, Record, RowState, World, recipes,
};
use drakeflake_render::UserName;
use drakeflake_state::ManagedState;
use serde_json::{Value, json};

use super::loaded::Loaded;
use crate::hub::package_policy::Problem;
use crate::hub::recipes::Seen;

/// The open recipe with everything that decides what its page shows.
pub struct Shown<'a> {
    pub form: &'a Form<'a>,
    /// `None` until the present values are known.
    pub outcome: Option<&'a Outcome>,
    pub seen: Option<&'a Seen>,
    pub loaded: &'a Loaded,
    pub record: Option<&'a Record>,
    pub plan: &'a ManagedState,
    pub home: Option<&'a UserName>,
}

impl Shown<'_> {
    pub fn json(&self) -> Value {
        let form = self.form;
        let recipe = form.recipe;
        let problems = self.problems();
        let ready = self
            .outcome
            .filter(|outcome| self.is_ready(outcome, &problems));

        json!({
            "id": recipe.id,
            "title": recipe.title,
            "summary": recipe.summary,
            "missing": missing(form.off.as_ref()),
            "questions": form.questions.iter().map(question).collect::<Value>(),
            "users": self.loaded.names,
            "user": form.user,
            "home": self.home,
            "groups": form.groups.iter().map(|(name, root)| json!({ "name": name, "root": root })).collect::<Value>(),
            "known": self.outcome.is_some(),
            "conflicts": self.outcome.map(|outcome| &outcome.conflicts),
            "problems": problems,
            "rows": self.outcome.map(|outcome| &outcome.rows),
            "notes": form.notes,
            "effect": recipe.effect,
            "steps": self.steps(),
            "stageable": ready.is_some_and(|outcome| !outcome.bundle.is_empty()),
            "done": ready.is_some_and(|outcome| outcome.bundle.is_empty()),
            "used": self.record.is_some_and(Record::has_staged),
        })
    }

    fn problems(&self) -> Vec<&Problem> {
        self.seen
            .into_iter()
            .flat_map(|seen| &seen.problems)
            .filter(|problem| !problem.is_solved(self.plan))
            .collect()
    }

    fn is_ready(&self, outcome: &Outcome, problems: &[&Problem]) -> bool {
        self.form.off.is_none()
            && !self.form.lacks_user()
            // What only the user can allow is said, but does not hold the recipe back.
            && problems.iter().all(|problem| problem.by_hand.is_some())
            && outcome.conflicts.iter().all(|conflict| conflict.off)
            && outcome
                .rows
                .iter()
                .all(|row| row.state != RowState::Expression)
    }

    fn steps(&self) -> Value {
        self.form
            .steps
            .iter()
            .map(|step| {
                json!({
                    "id": step.id,
                    "text": step.text,
                    "command": step.command,
                    "before": step.before,
                    "ticked": self.record.is_some_and(|record| record.ticked.contains(&step.id)),
                })
            })
            .collect()
    }
}

pub fn list(world: &World<'_>, memory: &Memory, plan: &ManagedState) -> Value {
    recipes()
        .iter()
        .filter(|recipe| recipe.kinds.contains(&world.kind))
        .map(|recipe| {
            json!({
                "id": recipe.id,
                "category": recipe.category,
                "title": recipe.title,
                "summary": recipe.summary,
                "keywords": recipe.keywords,
                "missing": missing(Form::new(recipe, world, &Choices::default()).off.as_ref()),
                "used": !Outcome::removal(&recipe.id, plan, memory).is_empty(),
            })
        })
        .collect()
}

fn question(asked: &Asked<'_>) -> Value {
    let question = asked.question;

    let choices: Value = asked
        .choices
        .iter()
        .map(|choice| {
            json!({
                "value": choice.value,
                "text": choice.text,
                "hint": choice.hint,
                "missing": missing(choice.missing.as_ref()),
            })
        })
        .collect();

    json!({
        "id": question.id,
        "kind": question.kind,
        "text": question.text,
        "help": question.help,
        "rare": question.rare,
        "answer": asked.answer,
        "detected": asked.detected,
        "choices": choices,
    })
}

fn missing(missing: Option<&Missing>) -> Value {
    let (kind, name) = match missing {
        None => return Value::Null,
        Some(Missing::Option(name)) => ("option", name.as_str()),
        Some(Missing::Package(attr)) => ("package", attr.as_str()),
        Some(Missing::NoBattery) => ("no-battery", ""),
        Some(Missing::UnknownBattery) => ("unknown-battery", ""),
        Some(Missing::NotIntel) => ("not-intel", ""),
    };

    json!({ "kind": kind, "name": name })
}

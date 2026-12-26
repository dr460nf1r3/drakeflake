use std::collections::{BTreeMap, BTreeSet, HashSet};

use drakeflake_hardware::{Cpu, Facts, Firmware, Mount, Virtualisation};
use drakeflake_render::PackageAttr;
use drakeflake_state::ManagedState;

use super::flakes::Base;
use crate::tests::Fixture;
use crate::{Asked, Choices, Config, Form, Memory, Outcome, Recipe};

/// Answers that differ from the suggested ones.
type Answers = BTreeMap<String, String>;

/// What one way to answer makes of an empty generated file.
pub struct Case {
    pub name: String,
    pub state: ManagedState,
    pub unfree: Vec<PackageAttr>,
    /// What the checklist asks the user to add.
    pub lines: Vec<String>,
}

struct Way {
    answers: Answers,
    /// Questions whose other answers are tried elsewhere.
    known: BTreeSet<String>,
}

/// Together these have everything that a recipe can need.
fn machines() -> [Facts; 2] {
    let made = |cpu, batteries: &[&str], chips: &[(u16, u8)], kind: &str| {
        let mut facts = Fixture::nixos()
            .on(Some(cpu), batteries)
            .with_graphics(chips)
            .facts
            .unwrap();

        facts.bluetooth = Some(vec!["hci0".to_owned()]);
        facts.wireless = Some(vec!["phy0".to_owned()]);
        facts.firmware = Some(Firmware::Uefi);
        facts.virtualisation = Some(Virtualisation::Vmx);
        facts.has_lid = true;
        facts.mounts = Some(vec![Mount {
            point: "/".into(),
            kind: kind.to_owned(),
            device: "/dev/sda1".to_owned(),
            is_bind: false,
        }]);
        facts
    };

    [
        made(Cpu::Intel, &["BAT0"], &[(0x8086, 0), (0x10de, 1)], "btrfs"),
        made(Cpu::Amd, &[], &[(0x1002, 0x65), (0x10de, 1)], "zfs"),
    ]
}

/// Every answer to every question once, and once the last answer to all of them.
pub fn cases(recipe: &Recipe, base: &Base, problems: &mut Vec<String>) -> Vec<Case> {
    let mut seen = HashSet::new();
    let mut found = Vec::new();

    let fitting = machines()
        .into_iter()
        .filter(|facts| recipe.needs.is_none_or(|need| need.is_met(facts)));

    for facts in fitting {
        let world = base.world(Some(&facts));
        let form = |answers: &Answers| Form::new(recipe, &world, &choices(answers));

        let mut open = vec![Way {
            answers: with_examples(form, Answers::new()),
            known: BTreeSet::new(),
        }];

        // A question of the last answers was tried before.
        open.push(Way {
            answers: last_answers(form),
            known: recipe
                .questions
                .iter()
                .map(|question| question.id.clone())
                .collect(),
        });

        while let Some(Way { answers, known }) = open.pop() {
            let form = form(&answers);

            if let Some(missing) = &form.off {
                problems.push(format!("{} is off: {missing:?}", recipe.id));
                break;
            }

            let asked: BTreeSet<String> = form
                .questions
                .iter()
                .map(|asked| asked.question.id.clone())
                .chain(known.iter().cloned())
                .collect();

            for question in &form.questions {
                if known.contains(&question.question.id) {
                    continue;
                }

                for other in answers_to(question) {
                    let mut answers = answers.clone();
                    answers.insert(question.question.id.clone(), other);

                    open.push(Way {
                        answers: with_examples(
                            |answers| Form::new(recipe, &world, &choices(answers)),
                            answers,
                        ),
                        known: asked.clone(),
                    });
                }
            }

            if let Some(case) = case(&form, &answers)
                && seen.insert(format!("{:?}", case.state))
            {
                found.push(case);
            }
        }
    }

    if found.is_empty() {
        problems.push(format!("{} has no case", recipe.id));
    }

    found
}

fn choices(answers: &Answers) -> Choices {
    Choices {
        answers: answers.clone(),
        ..Choices::default()
    }
}

/// Fills in what the user has to type.
fn with_examples<'a>(form: impl Fn(&Answers) -> Form<'a>, mut answers: Answers) -> Answers {
    while let Some(asked) = form(&answers)
        .questions
        .iter()
        .find(|asked| asked.problem.is_some())
    {
        let question = asked.question;
        let old = answers.insert(question.id.clone(), question.example.clone());
        assert_ne!(old.as_ref(), Some(&question.example), "{}", question.id);
    }

    answers
}

fn last_answers<'a>(form: impl Fn(&Answers) -> Form<'a>) -> Answers {
    let mut answers = Answers::new();

    loop {
        let form = form(&answers);

        let Some(asked) = form
            .questions
            .iter()
            .find(|asked| !answers.contains_key(&asked.question.id))
        else {
            return answers;
        };

        let last = answers_to(asked).pop().unwrap_or_default();
        answers.insert(asked.question.id.clone(), last);
    }
}

fn answers_to(asked: &Asked<'_>) -> Vec<String> {
    let question = asked.question;

    let suggested = asked
        .choices
        .iter()
        .filter(|choice| choice.missing.is_none())
        .map(|choice| choice.value.clone().into_owned());

    if question.kind.is_typed() {
        let nothing = question.optional.then(String::new);
        suggested
            .chain(nothing)
            .chain([question.example.clone()])
            .collect()
    } else {
        suggested.collect()
    }
}

/// `None` for answers that the app would not stage.
fn case(form: &Form<'_>, answers: &Answers) -> Option<Case> {
    let nothing = ManagedState::default();
    let config = Config {
        // An option that a setting depends on would count as set already.
        values: &BTreeMap::new(),
        files: &BTreeMap::new(),
        installed: &HashSet::new(),
        installed_home: &[],
        saved: &nothing,
        plan: &nothing,
    };

    let outcome = Outcome::new(form, &choices(answers), &config, &Memory::default());

    if !outcome.refusals.is_empty() {
        return None;
    }

    let mut state = ManagedState::default();

    for (name, option) in outcome.bundle.options {
        state.options.extend(option.map(|option| (name, option)));
    }

    for package in outcome.bundle.packages {
        match package.home {
            Some(user) => state.home_packages.entry(user).or_default(),
            None => &mut state.packages,
        }
        .insert(package.attr);
    }

    let given: Vec<String> = answers
        .iter()
        .map(|(question, answer)| format!("{question}={answer}"))
        .collect();

    Some(Case {
        name: format!("{} {}", form.recipe.id, given.join(" ")),
        state,
        unfree: form.unfree.iter().map(|attr| (*attr).clone()).collect(),
        lines: form.steps.iter().map(|todo| todo.line.clone()).collect(),
    })
}

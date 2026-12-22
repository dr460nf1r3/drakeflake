use drakeflake_pulls::{Facts, Note, PullState, Sources, Step, Target, Tracked};
use serde_json::{Value, json};

/// The newest entry comes first.
pub fn pulls(pulls: &[Tracked], sources: &Sources) -> Value {
    pulls
        .iter()
        .rev()
        .map(|pull| row(pull, sources.facts(pull)))
        .collect()
}

pub fn inputs(sources: &Sources) -> Value {
    sources
        .iter()
        .map(|(name, repo)| json!({"name": name, "repo": repo}))
        .collect()
}

fn row(pull: &Tracked, facts: Option<&Facts>) -> Value {
    let repo = &pull.repo;
    let number = pull.number;

    json!({
        "input": pull.input,
        "repo": repo,
        "name": repo.name(),
        "number": number,
        "title": pull.title,
        "url": format!("https://github.com/{repo}/pull/{number}"),
        "state": match pull.state {
            PullState::Open => "open",
            PullState::Closed => "closed",
            PullState::Merged(_) => "merged",
        },
        "checked_at": pull.checked_at,
        "steps": facts.map_or_else(|| json!([]), |facts| steps(pull, facts)),
        "note": facts.map_or_else(|| json!({"kind": "no-input"}), |facts| note(pull, facts)),
        "done": facts.is_some_and(|facts| pull.is_done(facts)),
        "unchecked": facts.is_some_and(|facts| pull.is_unchecked(facts)),
        "waits_for_update": facts.is_some_and(|facts| pull.waits_for_update(facts)),
    })
}

/// Only a merged pull request has steps to go.
fn steps(pull: &Tracked, facts: &Facts) -> Value {
    if pull.merge_commit().is_none() {
        return json!([]);
    }

    pull.route(facts)
        .steps
        .into_iter()
        .map(|(step, target)| {
            let answer = pull.answers.get(&step);

            json!({
                "step": step,
                "branch": match &target {
                    Target::Branch(name) => name.as_str(),
                    Target::Merge | Target::Commit(_) => "",
                },
                "reached": pull.has_reached(step, &target),
                "at": answer.filter(|_| step != Step::Merged).map_or(0, |answer| answer.at),
            })
        })
        .collect()
}

fn note(pull: &Tracked, facts: &Facts) -> Value {
    match pull.route(facts).note {
        Some(Note::OtherBranch { base, follows }) => json!({
            "kind": "other-branch",
            "base": base,
            "follows": follows,
        }),
        Some(Note::Pinned) => json!({"kind": "pinned"}),
        None => Value::Null,
    }
}

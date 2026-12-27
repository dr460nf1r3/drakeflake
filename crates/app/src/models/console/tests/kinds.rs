use super::{lines, post, screen};
use crate::hub::{ConsoleMsg, ConsoleSession};
use crate::models::console::ConsoleModel;

pub(super) fn kinds(model: &ConsoleModel) -> Vec<(&str, &str, bool)> {
    model
        .log
        .iter()
        .map(|line| (line.text.as_str(), line.kind.as_str(), line.hidden))
        .collect()
}

#[test]
fn lines_carry_their_kind() {
    let mut model = ConsoleModel::default();
    lines(
        &mut model,
        &[
            "$ nixos-rebuild switch",
            "error: attribute missing",
            "build failed with error: x",
            "Failed to save",
            "Saved 2 files.",
            "Finished successfully",
            "Not checking switch inhibitors (action = test)",
            "Not writing: the file is in use.",
        ],
    );

    let shown: Vec<&str> = kinds(&model).iter().map(|&(_, kind, _)| kind).collect();
    assert_eq!(
        shown.join(" "),
        "command error error error ok ok plain error"
    );
}

#[test]
fn prompt_lines_are_hidden() {
    let mut model = ConsoleModel::default();
    lines(
        &mut model,
        &[
            "[sudo] password for alice:  ",
            "Proceed? ( Y / n )",
            "Continue [y/N]",
            "the password was changed",
            "yes/no",
        ],
    );

    let hidden: Vec<bool> = kinds(&model).iter().map(|&(_, _, hidden)| hidden).collect();
    assert_eq!(hidden, [true, true, true, false, false]);
}

#[test]
fn the_errors_of_the_app_are_marked_however_they_are_worded() {
    let mut model = ConsoleModel::default();
    let text = "Generation 2 does not exist";
    lines(&mut model, &[text]);
    post(&mut model, ConsoleMsg::Error(text.to_owned()));

    assert_eq!(
        kinds(&model),
        [(text, "plain", false), (text, "error", false)]
    );
}

#[test]
fn the_last_line_is_what_the_program_does() {
    let cases: [(&[&str], &str); 5] = [
        (&["copying path", ""], "copying path"),
        (
            &["┏━ Dependency Graph:", "┃ ⏵ firefox building", "┗━ ⏱ 21s"],
            "⏵ firefox building",
        ),
        (
            &["unpacking", "┏━ 1 Errors:", "┃", "┗ Elapsed 21s"],
            "unpacking",
        ),
        (
            &["Waiting for an answer", "Keep it? (120 seconds) [y/N]"],
            "Waiting for an answer",
        ),
        (&["┗ Elapsed 21s"], ""),
    ];

    for (rows, expected) in cases {
        let mut model = ConsoleModel::default();
        screen(&mut model, ConsoleSession::default(), 0, rows, rows.len());

        assert_eq!(model.last_line(), expected, "{rows:?}");
    }
}

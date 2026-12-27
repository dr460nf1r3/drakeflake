mod explanation;
mod recorded;

use qtbridge::QListModel as _;
use serde_json::json;

use super::{ConsoleModel, MAX_LOG_LINES};
use crate::hub::emulator::{Changes, Colour, Row, Span, Style};
use crate::hub::{ConsoleMsg, ConsoleSession, HomeConflict, Question};

fn post(model: &mut ConsoleModel, message: ConsoleMsg) {
    model.hub.mail().console.post(message);
    model.drain();
}

fn lines(model: &mut ConsoleModel, lines: &[&str]) {
    let lines = lines.iter().map(|&line| line.to_owned()).collect();
    post(model, ConsoleMsg::Lines(lines));
}

fn row(style: Style, text: &str) -> Row {
    Row::from(vec![Span {
        style,
        text: text.to_owned(),
    }])
}

fn screen(
    model: &mut ConsoleModel,
    session: ConsoleSession,
    first: usize,
    rows: &[&str],
    total: usize,
) {
    let rows = rows
        .iter()
        .map(|text| row(Style::default(), text))
        .collect();

    let changes = Changes {
        scrolled: Vec::new(),
        first,
        rows,
        total,
    };

    post(model, ConsoleMsg::Screen { session, changes });
}

fn shown(model: &ConsoleModel) -> Vec<&str> {
    model.log.iter().map(|line| line.text.as_str()).collect()
}

#[test]
fn the_view_lists_the_newest_line_first() {
    let mut model = ConsoleModel::default();
    lines(&mut model, &["a", "b", "c"]);

    assert_eq!(model.get(0).map(|line| line.text.as_str()), Some("c"));
    assert_eq!(model.get(2).map(|line| line.text.as_str()), Some("a"));
    assert!(model.get(3).is_none());
    assert_eq!(model.log_text(), "a\nb\nc");

    model.clear_log();
    assert_eq!(model.line_count(), 0_i32);
}

#[test]
fn old_lines_are_dropped_beyond_the_limit() {
    let mut model = ConsoleModel::default();
    let many: Vec<String> = (0..MAX_LOG_LINES + 2).map(|n| n.to_string()).collect();
    post(&mut model, ConsoleMsg::Lines(many));

    assert_eq!(model.log.len(), MAX_LOG_LINES);
    assert_eq!(model.log.front().map(|line| line.text.as_str()), Some("2"));
}

#[test]
fn clearing_forgets_the_live_block() {
    let mut model = ConsoleModel::default();
    lines(&mut model, &["note"]);
    screen(&mut model, ConsoleSession::from(1), 0, &["a", "b"], 2);
    model.clear_log();

    screen(&mut model, ConsoleSession::from(1), 0, &["a", "b"], 2);
    screen(&mut model, ConsoleSession::from(1), 0, &["a", "c"], 2);
    assert_eq!(shown(&model), ["a", "c"]);
}

#[test]
fn dropped_lines_move_the_live_block_up() {
    let mut model = ConsoleModel::default();
    lines(&mut model, &["n1", "n2", "n3"]);
    screen(&mut model, ConsoleSession::from(1), 0, &["a", "b"], 2);
    let filler: Vec<String> = (0..MAX_LOG_LINES - 5).map(|n| n.to_string()).collect();
    post(&mut model, ConsoleMsg::Lines(filler));
    assert_eq!(model.log.len(), MAX_LOG_LINES);

    lines(&mut model, &["x", "y"]);
    assert_eq!(model.screen_block.map(|block| block.base), Some(1));

    screen(&mut model, ConsoleSession::from(1), 0, &["a", "c"], 2);
    assert_eq!(model.log.len(), MAX_LOG_LINES);
    assert_eq!(shown(&model).get(1..3), Some(["a", "c"].as_slice()));
}

#[test]
fn a_clipped_live_block_leaves_the_lines_below_it_alone() {
    let mut model = ConsoleModel::default();
    screen(&mut model, ConsoleSession::from(1), 0, &["a", "b"], 2);
    let filler: Vec<String> = (0..MAX_LOG_LINES - 1).map(|n| n.to_string()).collect();
    post(&mut model, ConsoleMsg::Lines(filler));
    assert_eq!(shown(&model).get(..2), Some(["b", "0"].as_slice()));

    screen(&mut model, ConsoleSession::from(1), 0, &["a", "c"], 2);
    assert_eq!(model.log.len(), MAX_LOG_LINES);
    assert_eq!(shown(&model).get(..3), Some(["c", "0", "1"].as_slice()));
}

#[test]
fn a_live_display_redraws_its_own_rows() {
    let mut model = ConsoleModel::default();
    lines(&mut model, &["note"]);
    screen(
        &mut model,
        ConsoleSession::from(1),
        0,
        &["tree", "clock 1s"],
        2,
    );
    screen(&mut model, ConsoleSession::from(1), 1, &["clock 2s"], 2);
    assert_eq!(shown(&model), ["note", "tree", "clock 2s"]);

    lines(&mut model, &["after"]);
    screen(
        &mut model,
        ConsoleSession::from(1),
        0,
        &["build a", "tree", "clock 3s"],
        3,
    );
    assert_eq!(
        shown(&model),
        ["note", "build a", "tree", "clock 3s", "after"]
    );

    screen(&mut model, ConsoleSession::from(1), 0, &["tree"], 1);
    assert_eq!(shown(&model), ["note", "tree", "after"]);

    screen(&mut model, ConsoleSession::from(2), 0, &["tree"], 1);
    assert_eq!(shown(&model), ["note", "tree", "after", "tree"]);
}

fn scroll(model: &mut ConsoleModel, scrolled: &[&str], rows: &[&str]) {
    let plain = |texts: &[&str]| -> Vec<Row> {
        texts
            .iter()
            .map(|text| row(Style::default(), text))
            .collect()
    };

    let changes = Changes {
        scrolled: plain(scrolled),
        first: 0,
        rows: plain(rows),
        total: rows.len(),
    };

    post(
        model,
        ConsoleMsg::Screen {
            session: ConsoleSession::from(1),
            changes,
        },
    );
}

#[test]
fn rows_that_left_the_screen_stay_above_the_live_block() {
    let mut model = ConsoleModel::default();
    lines(&mut model, &["$ run"]);
    scroll(&mut model, &[], &["a", "b"]);
    scroll(&mut model, &["a"], &["b", "c"]);
    scroll(&mut model, &["b", "c", "d"], &["e", "f"]);
    assert_eq!(shown(&model), ["$ run", "a", "b", "c", "d", "e", "f"]);

    screen(&mut model, ConsoleSession::from(1), 1, &["g"], 2);
    assert_eq!(shown(&model), ["$ run", "a", "b", "c", "d", "e", "g"]);
}

#[test]
fn a_run_longer_than_the_limit_keeps_its_newest_rows() {
    let mut model = ConsoleModel::default();
    let many: Vec<String> = (0..MAX_LOG_LINES + 9).map(|n| n.to_string()).collect();
    let texts: Vec<&str> = many.iter().map(String::as_str).collect();
    let (scrolled, rows) = texts.split_at(MAX_LOG_LINES + 7);
    scroll(&mut model, scrolled, rows);
    scroll(&mut model, &rows[..1], &[rows[1], "end"]);

    assert_eq!(model.log.len(), MAX_LOG_LINES);
    assert_eq!(
        shown(&model)[MAX_LOG_LINES - 3..],
        [rows[0], rows[1], "end"]
    );
}

#[test]
fn program_output_is_recoloured_with_the_theme() {
    let mut model = ConsoleModel::default();
    lines(&mut model, &["plain"]);
    let red = Style {
        fg: Colour::Ansi(1),
        ..Style::default()
    };

    let changes = Changes {
        scrolled: Vec::new(),
        first: 0,
        rows: vec![row(red, "red")],
        total: 1,
    };

    post(
        &mut model,
        ConsoleMsg::Screen {
            session: ConsoleSession::from(1),
            changes,
        },
    );

    let html = |console: &ConsoleModel| {
        console
            .log
            .iter()
            .map(|line| line.html.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!(shown(&model), ["plain", "red"]);
    let before = html(&model);

    model.set_console_palette(json!([
        "#000", "#f00", "#0f0", "#ff0", "#00f", "#f0f", "#0ff", "#fff"
    ]));
    let after = html(&model);
    assert_eq!(
        after.first().map(String::as_str),
        Some(""),
        "plain lines have no markup"
    );
    assert_ne!(after.get(1), before.get(1));
    assert!(
        after.get(1).is_some_and(|line| line.contains("#ff0000")),
        "{after:?}"
    );

    model.set_console_palette(json!("red"));
    assert_eq!(html(&model), before);
}

#[test]
fn answering_closes_the_question() {
    let mut model = ConsoleModel::default();
    let question = Question {
        text: "Password for root:".to_owned(),
        password: true,
        core: "Password for root".to_owned(),
    };

    post(&mut model, ConsoleMsg::Prompt(Some(question)));
    assert!(model.prompt_password());
    assert_eq!(model.prompt_core(), "Password for root");

    model.answer(crate::hub::Answer::No);
    assert_eq!(
        (model.prompt(), model.prompt_core()),
        (String::new(), String::new())
    );
    assert!(!model.prompt_password());
    post(&mut model, ConsoleMsg::Prompt(None));
    assert!(!model.prompt_password());
}

fn kinds(model: &ConsoleModel) -> Vec<(&str, &str, bool)> {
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
fn an_asked_question_hides_its_earlier_and_later_echo() {
    let mut model = ConsoleModel::default();
    lines(&mut model, &["Activate the new generation now", "other"]);
    let question = Question {
        text: "Activate the new generation now?".to_owned(),
        password: false,
        core: "Activate the new generation now".to_owned(),
    };

    post(&mut model, ConsoleMsg::Prompt(Some(question)));
    lines(&mut model, &["> Activate the new generation now"]);

    let hidden: Vec<bool> = kinds(&model).iter().map(|&(_, _, hidden)| hidden).collect();
    assert_eq!(hidden, [true, false, true]);
    assert_eq!(model.get(0).map(|line| line.hidden), Some(true));
}

#[test]
fn a_password_question_is_not_remembered() {
    let mut model = ConsoleModel::default();
    let question = Question {
        text: "Enter passphrase".to_owned(),
        password: true,
        core: "Enter passphrase".to_owned(),
    };

    post(&mut model, ConsoleMsg::Prompt(Some(question)));
    lines(&mut model, &["Enter passphrase"]);

    assert_eq!(kinds(&model), [("Enter passphrase", "plain", false)]);
}

#[test]
fn files_in_the_way_are_shown_until_the_next_run() {
    let mut model = ConsoleModel::default();
    let file = || Some(HomeConflict::InTheWay("/home/alice/.bashrc".to_owned()));

    post(&mut model, ConsoleMsg::HomeConflict(file()));
    post(&mut model, ConsoleMsg::HomeConflict(file()));
    post(
        &mut model,
        ConsoleMsg::HomeConflict(Some(HomeConflict::BackupExists(
            "/home/alice/.a.backup".to_owned(),
        ))),
    );
    post(
        &mut model,
        ConsoleMsg::HomeConflict(Some(HomeConflict::LinkInTheWay(
            "/home/alice/.b".to_owned(),
        ))),
    );
    assert_eq!(
        model.conflicts(),
        json!({
            "files": ["/home/alice/.bashrc"],
            "backups": ["/home/alice/.a.backup"],
            "links": ["/home/alice/.b"],
        })
    );

    post(&mut model, ConsoleMsg::HomeConflict(None));
    assert_eq!(
        model.conflicts(),
        json!({ "files": [], "backups": [], "links": [] })
    );
}

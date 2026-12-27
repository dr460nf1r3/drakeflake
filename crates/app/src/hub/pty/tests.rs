mod flood;
mod input;
mod lines;
mod quiet;
mod report;

use std::io::Read as _;
use std::sync::Arc;

use super::handle::{TERMINAL_COLUMNS, TERMINAL_ROWS, window_size};
use super::spawn::spawn_in_pty;
use super::*;
use crate::hub::Hub;
use crate::hub::argv::arg;
use crate::hub::emulator::Row;

fn shown(screen: &mut Emulator) -> Output<'_> {
    Output {
        visibility: Visibility::Shown,
        screen,
        lines: None,
    }
}

#[test]
fn secret_prompts_are_recognised() {
    for prompt in [
        "Enter passphrase for key '/home/alpha/.ssh/id_ed25519': ",
        "Enter PIN for ED25519-SK key /home/alpha/.ssh/id_ed25519_sk: ",
        "[sudo] Passwort für alpha: ",
        "[sudo] alpha 的密码：",
        "[sudo] password for nico:",
        "[sudo] password for nico: ",
        "doas (nico@box) password:",
        "Password:",
        "Password for nico:",
    ] {
        assert!(looks_like_secret_prompt(prompt), "{prompt}");
    }

    for line in [
        "? Apply the config? (y/N)",
        "updated password policy",
        "Password changed.",
    ] {
        assert!(!looks_like_secret_prompt(line), "{line}");
    }
}

#[test]
fn redraws_and_questions() {
    assert!(looks_like_question("Apply the config? [y/N]"));
    assert!(looks_like_question("> Do you want to continue?"));
    assert!(!looks_like_question("building foo"));
    assert!(!looks_like_question("Keep it? (120 seconds) [y/N]"));
}

#[test]
fn a_no_ends_only_the_questions_of_nh() {
    assert!(ends_on_no("? Apply the config? (y/N)"));
    assert!(
        !ends_on_no("Apply the config?"),
        "the script for nix-darwin"
    );
    assert!(!ends_on_no("allow configuration setting? (y/N)"));
}

#[test]
fn question_cores_drop_markers_and_choices() {
    for (prompt, core) in [
        ("? Apply the config? (y/N)", "Apply the config?"),
        (
            "> Do you want to continue? [Y/n] ",
            "Do you want to continue?",
        ),
        ("✔ Proceed ( y / N ) now", "Proceed"),
        ("Continue? [y/N]", "Continue?"),
        ("×   Overwrite?", "Overwrite?"),
        ("Delete (yes/no)?", "Delete (yes/no)?"),
        ("[sudo] password for nico:", "[sudo] password for nico:"),
        ("(y/n)", ""),
        ("", ""),
    ] {
        assert_eq!(question_core(prompt), core, "{prompt}");
    }
}

#[test]
fn a_quiet_run_never_waits_for_a_frame() {
    let mut screen = Emulator::new(80, 24);
    screen.feed(b"switching...\r\n");
    let mut output = shown(&mut screen);

    assert_eq!(output.next_wait(FRAME_INTERVAL * 2), Duration::ZERO);

    output.visibility = Visibility::Quiet;
    assert_eq!(output.next_wait(FRAME_INTERVAL * 2), POLL_INTERVAL);
}

#[test]
fn runs_in_a_terminal() {
    let (mut child, mut master) = spawn_in_pty(
        OsStr::new("sh"),
        &[arg("-c"), arg("test -t 0 && echo tty && stty size")],
        Path::new("/"),
        window_size(100, 30),
    )
    .unwrap();

    let mut output = String::new();

    #[expect(
        clippy::verbose_file_reads,
        reason = "a pseudo-terminal has no path to read from"
    )]
    master.read_to_string(&mut output).ok();
    assert!(child.wait().unwrap().success());
    assert!(output.contains("tty"));
    assert!(output.contains("30 100"), "{output}");
}

#[test]
fn questions_are_answered_through_the_hub() {
    let hub = Arc::new(Hub::default());
    let runner = Exclusive::detached(&hub);
    let worker = std::thread::spawn(move || {
        runner.stream_pty(
            OsStr::new("sh"),
            &[
                arg("-c"),
                arg("printf 'Continue? [y/N] '; read answer; echo got:$answer"),
            ],
            Path::new("/"),
        )
    });

    let mut asked = String::new();
    let mut output = Vec::new();
    let started = Instant::now();

    while !worker.is_finished() && started.elapsed() < Duration::from_secs(10) {
        for message in hub.mail.console.take() {
            match message {
                ConsoleMsg::Prompt(Some(question)) => {
                    asked = question.text;
                    hub.answer(Answer::Yes);
                }
                ConsoleMsg::Screen {
                    changes,
                    session: _,
                } => output.extend(changes.rows),
                ConsoleMsg::Prompt(None)
                | ConsoleMsg::Lines(_)
                | ConsoleMsg::Error(_)
                | ConsoleMsg::HomeConflict(_)
                | ConsoleMsg::Explain(_) => {}
            }
        }

        std::thread::sleep(Duration::from_millis(50));
    }

    assert!(worker.join().unwrap().is_success(), "the script failed");
    for message in hub.mail.console.take() {
        if let ConsoleMsg::Screen {
            changes,
            session: _,
        } = message
        {
            output.extend(changes.rows);
        }
    }

    assert_eq!(asked, "Continue? [y/N]");
    assert!(
        output.iter().any(|line| line.text().contains("got:y")),
        "{output:?}"
    );
}

#[test]
fn a_missing_working_directory_is_an_error_naming_it() {
    let error = spawn_in_pty(
        OsStr::new("true"),
        &[],
        Path::new("/nonexistent/flake-dir"),
        window_size(80, 24),
    )
    .unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(
        error.to_string().contains("/nonexistent/flake-dir"),
        "{error}"
    );
}

#[test]
fn output_arriving_after_the_exit_is_still_collected() {
    let (sender, receiver) = mpsc::channel();
    sender.send(b"last error\n".to_vec()).unwrap();
    drop(sender);

    let mut screen = Emulator::new(140, 40);
    drain_after_exit(&mut shown(&mut screen), &receiver);
    screen.take_changes();
    assert_eq!(
        screen.rows().map(|row| row.text()).collect::<Vec<_>>(),
        ["last error".to_owned()]
    );
}

#[test]
fn a_character_split_across_reads_is_shown_whole() {
    let (sender, receiver) = mpsc::channel();
    let bytes = "a\u{e9}\u{1f600}".as_bytes();

    for byte in bytes {
        sender.send(vec![*byte]).unwrap();
    }

    drop(sender);
    let mut screen = Emulator::new(80, 24);
    feed_queued(&mut shown(&mut screen), &receiver);
    screen.take_changes();

    assert_eq!(
        screen.rows().map(|row| row.text()).collect::<Vec<_>>(),
        ["a\u{e9}\u{1f600}".to_owned()]
    );
}

#[test]
fn a_gone_reader_does_not_end_the_wait_for_the_program() {
    let hub = Arc::new(Hub::default());
    let (sender, receiver) = mpsc::channel();
    drop(sender);

    let mut child = std::process::Command::new("sleep")
        .arg("0.3")
        .spawn()
        .unwrap();

    let started = Instant::now();
    let mut screen = Emulator::new(80, 24);
    let mut output = shown(&mut screen);

    let status = Exclusive::detached(&hub).pump_pty("sleep", &mut child, &receiver, &mut output);

    assert!(matches!(status, Exit::Status(status) if status.success()));
    assert!(started.elapsed() >= Duration::from_millis(250));
}

#[test]
fn the_last_output_of_a_quick_program_is_shown() {
    let hub = Arc::new(Hub::default());
    let outcome = Exclusive::detached(&hub).stream_pty(
        OsStr::new("sh"),
        &[arg("-c"), arg("echo first; sleep 0.2; echo last; exit 3")],
        Path::new("/"),
    );

    let output: Vec<String> = hub
        .mail
        .console
        .take()
        .into_iter()
        .filter_map(|message| match message {
            ConsoleMsg::Screen {
                changes,
                session: _,
            } => Some(changes.rows.iter().map(Row::text).collect::<Vec<_>>()),
            ConsoleMsg::Prompt(_)
            | ConsoleMsg::Lines(_)
            | ConsoleMsg::Error(_)
            | ConsoleMsg::HomeConflict(_)
            | ConsoleMsg::Explain(_) => None,
        })
        .flatten()
        .collect();

    assert_eq!(outcome, Outcome::Failed);
    assert!(output.iter().any(|row| row.contains("last")), "{output:?}");
}

#[test]
fn output_longer_than_the_terminal_is_shown_whole() {
    let hub = Arc::new(Hub::default());
    let outcome = Exclusive::detached(&hub).stream_pty(
        OsStr::new("sh"),
        &[arg("-c"), arg("seq 1 300; sleep 0.2; seq 301 600")],
        Path::new("/"),
    );

    let mut left = Vec::new();
    let mut screen = Vec::new();

    for message in hub.mail.console.take() {
        if let ConsoleMsg::Screen {
            changes,
            session: _,
        } = message
        {
            left.extend(changes.scrolled);
            screen.truncate(changes.first);
            screen.extend(changes.rows);
        }
    }

    left.extend(screen);
    let shown: Vec<String> = left.iter().map(Row::text).collect();
    let printed: Vec<String> = (1_i32..=600_i32).map(|line| line.to_string()).collect();

    assert_eq!(outcome, Outcome::Succeeded);
    assert_eq!(shown, printed);
}

#[test]
fn cancel_interrupts_a_running_program() {
    let hub = Arc::new(Hub::default());
    let run = Exclusive::detached(&hub);
    let cancel = run.cancel_token();
    let worker = std::thread::spawn(move || {
        run.stream_pty(OsStr::new("sleep"), &[arg("30")], Path::new("/"))
    });

    // drakeflake-lint: allow(tests-do-not-sleep) The program prints nothing that tells when it runs.
    std::thread::sleep(Duration::from_millis(500));
    cancel.cancel();
    let started = Instant::now();

    while !worker.is_finished() && started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(50));
    }

    assert!(worker.is_finished(), "Ctrl-C did not end the program");
    assert_eq!(worker.join().unwrap(), Outcome::Cancelled);
}

#[test]
#[ignore = "needs DRAKEFLAKE_NOM (nom binary) and DRAKEFLAKE_NOM_INSTALLABLE"]
fn live_nix_output_monitor() {
    let (Ok(nom), Ok(installable)) = (
        std::env::var("DRAKEFLAKE_NOM"),
        std::env::var("DRAKEFLAKE_NOM_INSTALLABLE"),
    ) else {
        return;
    };

    let (mut child, mut master) = spawn_in_pty(
        OsStr::new(&nom),
        &[
            arg("build"),
            arg(installable),
            arg("--rebuild"),
            arg("--no-link"),
        ],
        Path::new("/"),
        window_size(TERMINAL_COLUMNS, TERMINAL_ROWS),
    )
    .unwrap();

    let mut raw = Vec::new();

    #[expect(
        clippy::verbose_file_reads,
        reason = "a pseudo-terminal has no path to read from"
    )]
    master.read_to_end(&mut raw).ok();

    child.wait().ok();

    let mut screen = Emulator::new(usize::from(TERMINAL_COLUMNS), usize::from(TERMINAL_ROWS));
    screen.feed(&raw);
    let changes = screen.take_changes().unwrap();

    assert!(changes.total > 0);
}

mod level;

use core::time::Duration;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::*;
use crate::context::Context;

const NO_ARGS: &[&str] = &[];

fn system() -> Context {
    Context::system()
}

fn logged(program: &str, args: &[&str]) -> String {
    command_line(
        OsStr::new(program),
        &args.iter().map(OsString::from).collect::<Vec<_>>(),
    )
}

fn surviving_grandchild(pid_file: &Path) -> Option<rustix::process::Pid> {
    let pid = std::fs::read_to_string(pid_file)
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();

    let pid = rustix::process::Pid::from_raw(pid).unwrap();

    let gone = (0_u8..60).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        rustix::process::test_kill_process(pid).is_err()
    });

    (!gone).then_some(pid)
}

#[test]
fn commands_time_out_and_report_missing_binaries() {
    let context = system();
    let err = context
        .command("sleep", ["5"], Duration::from_millis(200))
        .unwrap_err();

    assert!(err.is_timeout(), "{err}");

    let cancelled_context = context.child();
    cancelled_context.cancel();

    let cancelled = cancelled_context
        .command("sleep", ["5"], Duration::from_secs(5))
        .unwrap_err();

    assert!(cancelled.is_cancelled(), "{cancelled}");

    context
        .command("/nonexistent-binary", NO_ARGS, SHORT_TIMEOUT)
        .unwrap_err();

    let piped = context
        .command_with_input("cat", NO_ARGS, "from stdin", SHORT_TIMEOUT)
        .unwrap();

    assert_eq!(piped.stdout(), "from stdin");

    let ok = context.command("echo", ["hi"], SHORT_TIMEOUT).unwrap();
    assert!(ok.success());
    assert_eq!(ok.stdout().trim(), "hi");
}

#[test]
fn a_cancelled_load_kills_its_commands() {
    let context = system();
    let token = context.cancel_token().clone();
    let started = Instant::now();

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        token.cancel();
    });

    let result = context.command("sleep", ["30"], SHORT_TIMEOUT);

    result.unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn the_stderr_tail_keeps_the_last_lines() {
    assert_eq!(stderr_tail("just text"), "just text");
    assert_eq!(stderr_tail(""), "");
    assert_eq!(stderr_tail("a\n\n  b\nc\nd\ne"), "  b\nc\nd\ne");
}

#[test]
fn logged_command_lines_are_flat_and_short() {
    let expression = "let\n  x = 1;\nin\n  x";
    assert_eq!(
        logged("nix", &["eval", "--expr", expression]),
        "nix eval --expr let x = 1; in x"
    );

    let long = "a".repeat(LOGGED_ARG_CHARS + 1);
    let fits = "b".repeat(LOGGED_ARG_CHARS);
    let line = logged("nix", &[&long, &fits]);
    assert_eq!(
        line,
        format!("nix {}… {fits}", "a".repeat(LOGGED_ARG_CHARS))
    );
    assert_eq!(logged("true", NO_ARGS), "true");
}

#[test]
fn cancelled_and_timed_out_runs_are_typed() {
    let context = system();
    context.cancel();

    let cancelled = context.command("sleep", ["5"], SHORT_TIMEOUT).unwrap_err();

    assert!(cancelled.is_cancelled());
    assert_eq!(cancelled.to_string(), "sleep was cancelled");

    let timed_out = system()
        .command("sleep", ["5"], Duration::from_millis(100))
        .unwrap_err();

    assert!(!timed_out.is_cancelled());
    assert_eq!(timed_out.to_string(), "sleep timed out after 0s");
}

#[test]
fn a_working_directory_that_is_not_a_directory_is_an_error() {
    let invocation = Invocation::new("true", NO_ARGS, SHORT_TIMEOUT)
        .cwd(Some(Path::new("/nonexistent-drakeflake-dir")));

    let err = system().run(invocation).unwrap_err();

    assert_eq!(
        err,
        ExecError::NotADirectory {
            program: "true".to_owned(),
            dir: PathBuf::from("/nonexistent-drakeflake-dir"),
        }
    );
}

#[test]
fn a_timeout_stops_the_grandchildren_too() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let script = format!("sleep 30 & echo $! > {}; wait", pid_file.display());

    system()
        .command("sh", ["-c", &script], Duration::from_secs(1))
        .unwrap_err();

    assert_eq!(
        surviving_grandchild(&pid_file),
        None,
        "a grandchild survived the timeout"
    );
}

#[test]
fn a_command_that_ignores_sigterm_is_killed() {
    let started = Instant::now();
    let script = "trap '' TERM; while :; do sleep 1; done";
    let err = system()
        .command("sh", ["-c", script], Duration::from_millis(200))
        .unwrap_err();

    assert!(err.is_timeout(), "{err}");
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn logged_command_lines_hide_url_credentials() {
    let url = "https://u:secret@h.example/a?token=abc";
    let line = logged("nix", &["flake", "lock", "--override-input", "x", url]);

    assert_eq!(
        line,
        "nix flake lock --override-input x https://***@h.example/a?token=***"
    );
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf8_reaches_the_child_unchanged() {
    use std::os::unix::ffi::OsStringExt as _;

    let bytes = vec![b'a', 0xff, 0xfe, b'z'];
    let args = [
        OsString::from("-c"),
        OsString::from("printf '%s' \"$1\" | od -An -tx1"),
        OsString::from("sh"),
        OsString::from_vec(bytes),
    ];

    let captured = system().command("sh", &args, SHORT_TIMEOUT).unwrap();

    assert_eq!(captured.stdout().trim(), "61 ff fe 7a");
}

#[test]
fn signalling_a_group_reaches_it_and_ignores_a_gone_one() {
    use std::os::unix::process::{CommandExt as _, ExitStatusExt as _};

    let mut child = Command::new("sleep")
        .arg("10")
        .process_group(0)
        .spawn()
        .unwrap();

    signal_group(&child, Signal::TERM, "sleep");
    let status = child.wait().unwrap();

    assert_eq!(status.signal(), Some(15_i32));
    signal_group(&child, Signal::KILL, "sleep");
}

#[test]
fn a_failed_wait_stops_the_whole_group() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let script = format!("sleep 30 & echo $! > {}; wait", pid_file.display());
    let mut command = Command::new("sh");
    command.args(["-c", &script]);
    own_group(&mut command);
    let child = command.spawn().unwrap();
    let written = (0_u8..100).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        std::fs::read_to_string(&pid_file).is_ok_and(|pid| pid.ends_with('\n'))
    });

    assert!(written);

    let failing: Poll = |_| Err(std::io::Error::other("no status"));
    let err = wait_polling(child, "sh", SHORT_TIMEOUT, &CancelToken::new(), failing).unwrap_err();

    assert!(
        matches!(
            err,
            ExecError::Wait {
                program: _,
                cause: _
            }
        ),
        "{err}"
    );
    assert_eq!(surviving_grandchild(&pid_file), None);
}

#[test]
fn stderr_that_leaves_exec_hides_url_credentials() {
    let script = "echo 'fatal: https://user:token@host.example/r.git' >&2\necho next >&2; exit 1";
    let captured = system()
        .command("sh", ["-c", script], SHORT_TIMEOUT)
        .unwrap();

    assert_eq!(
        captured.stderr(),
        "fatal: https://***@host.example/r.git\nnext\n"
    );
}

#[test]
fn a_grandchild_holding_stdout_after_a_normal_exit_is_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let script = format!("sleep 30 & echo $! > {}; echo out", pid_file.display());
    let started = Instant::now();

    let captured = system()
        .command("sh", ["-c", &script], SHORT_TIMEOUT)
        .unwrap();

    assert!(started.elapsed() < Duration::from_secs(9));
    assert_eq!(captured.stdout(), "out\n");
    assert_eq!(
        surviving_grandchild(&pid_file),
        None,
        "a grandchild survived"
    );
}

#[test]
fn output_past_the_limit_is_a_typed_error() {
    let big = Invocation::new("head", ["-c", "9999", "/dev/zero"], SHORT_TIMEOUT);
    let err = system().run(big.max_output(1000)).unwrap_err();

    assert_eq!(
        err,
        ExecError::OutputTooLarge {
            program: "head".to_owned(),
            limit: 1000,
        }
    );

    let small = Invocation::new("echo", ["fits"], SHORT_TIMEOUT).max_output(1000);

    assert_eq!(system().run(small).unwrap().stdout(), "fits\n");
}

#[test]
fn variables_set_on_an_invocation_reach_the_program() {
    let invocation =
        Invocation::new("sh", ["-c", "printf %s \"$LC_ALL\""], SHORT_TIMEOUT).env("LC_ALL", "C");

    assert_eq!(system().run(invocation).unwrap().stdout(), "C");
}

#[test]
fn only_exit_code_zero_is_success() {
    let ended = |code| Captured::new(code, Vec::new(), String::new());

    assert!(ended(Some(0_i32)).success());
    assert!(!ended(Some(1_i32)).success());
    assert!(!ended(None).success());
}

#[test]
fn stdout_bytes_keep_what_utf8_cannot_hold() {
    let raw = system()
        .command("sh", ["-c", r"printf '\377'"], SHORT_TIMEOUT)
        .unwrap();

    assert_eq!(raw.stdout_bytes(), [0xff]);
    assert_eq!(raw.stdout(), "\u{fffd}");

    let text = system().command("echo", ["hi"], SHORT_TIMEOUT).unwrap();

    assert_eq!(text.stdout_bytes(), text.stdout().as_bytes());
    assert_eq!(text.stdout(), "hi\n");
}

#[test]
fn stderr_lines_reach_the_sink_and_stay_captured() {
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let shared = std::sync::Arc::clone(&seen);
    let sink = LineSink::new(move |line| shared.lock().unwrap().push(line.to_owned()));

    let captured = system()
        .run(
            Invocation::new(
                "sh",
                ["-c", "echo building >&2; echo out; printf 'last' >&2"],
                Duration::from_secs(10),
            )
            .stderr_lines(sink),
        )
        .unwrap();

    assert_eq!(*seen.lock().unwrap(), ["building", "last"]);
    assert_eq!(captured.stderr(), "building\nlast");
    assert_eq!(captured.stdout(), "out\n");
}

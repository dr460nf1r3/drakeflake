use drakeflake_exec::Captured;
use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const HINT: &str = "Hint: You are currently not seeing messages from other users and the system.\n";

fn read(manager: Manager, answer: Captured, after: Option<&Cursor>) -> (Vec<String>, Journal) {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(answer)]);
    let unit = "backup.service".parse().unwrap();
    let found = journal(&exec, manager, &unit, after).unwrap();

    let args = runner.calls()[0]
        .args
        .iter()
        .map(|arg| arg.to_str().unwrap().to_owned())
        .collect();

    (args, found)
}

fn hinted(stdout: &str) -> Captured {
    Captured::new(Some(0), stdout.into(), HINT.to_owned())
}

#[test]
fn the_log_goes_on_from_its_cursor() {
    let output =
        "2026 host a[1]: -- cursor: fake\n2026 host a[1]: <b>end</b>\n-- cursor: s=1;i=2\n";

    let (args, found) = read(Manager::System, success(output), None);

    let Journal::Read(entries) = found else {
        panic!("no log");
    };

    assert_eq!(args[..2], ["--unit", "backup.service"]);
    assert_eq!(
        entries.text,
        "2026 host a[1]: -- cursor: fake\n2026 host a[1]: <b>end</b>"
    );
    assert_eq!(entries.cursor, Some(Cursor("s=1;i=2".to_owned())));

    let (later_args, later) = read(
        Manager::User,
        hinted("-- No entries --\n"),
        entries.cursor.as_ref(),
    );

    assert_eq!(later_args[0], "--user-unit");
    assert!(later_args.contains(&"--after-cursor=s=1;i=2".to_owned()));
    assert_eq!(later, Journal::Read(Entries::default()));
}

#[test]
fn a_user_without_the_group_is_told_so_and_still_reads_own_units() {
    let nothing = hinted("-- No entries --\n");
    assert_eq!(read(Manager::System, nothing, None).1, Journal::NoAccess);

    let refused = failure("No journal files were opened due to insufficient permissions.\n");
    assert_eq!(read(Manager::System, refused, None).1, Journal::NoAccess);

    let own = hinted("2026 host a[1]: hello\n-- cursor: s=1\n");
    assert!(matches!(
        read(Manager::User, own, None).1,
        Journal::Read(entries) if entries.text == "2026 host a[1]: hello"
    ));
}

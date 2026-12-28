use std::os::unix::fs::symlink;
use std::process::Command;
use std::time::Instant;

use super::*;
use crate::hub::find_program;

fn wait_for(system: &Mailbox<SystemMsg>, wanted: bool) {
    let end = Instant::now() + Duration::from_secs(20);

    while !system
        .take()
        .iter()
        .any(|message| matches!(message, SystemMsg::AsksPassword(waits) if *waits == wanted))
    {
        assert!(Instant::now() < end, "nothing said {wanted}");
        thread::sleep(Duration::from_millis(20));
    }
}

/// As below nh, and as pkexec turns into the program that it starts.
#[test]
fn a_dialog_below_another_program_is_noticed_until_it_is_answered() {
    let dir = tempfile::tempdir().unwrap();
    let dialog = dir.path().join(DIALOG);
    symlink(find_program("bash").unwrap(), &dialog).unwrap();

    let system = Mailbox::default();
    let script = format!("{} -c 'read answer; exec sleep 1'; true", dialog.display());

    watched(&system, || {
        let mut below = Command::new("sh")
            .args(["-c", &script])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();

        wait_for(&system, true);
        drop(below.stdin.take());
        wait_for(&system, false);
        below.wait().unwrap();
    });
}

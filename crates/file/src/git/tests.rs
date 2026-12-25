use std::os::unix::ffi::OsStrExt as _;

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

#[test]
fn git_gets_the_raw_file_name_after_a_separator() {
    let name = OsStr::from_bytes(b"-n\xff.nix");
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(""))]);
    git_track(&exec, &Path::new("/etc/nixos").join(name)).unwrap();

    assert_eq!(
        runner.calls()[0]
            .args
            .iter()
            .rev()
            .take(2)
            .collect::<Vec<_>>(),
        [name, OsStr::new("--")]
    );
}

use super::*;
use crate::tests::write;

fn system(files: &[(&str, &str)]) -> tempfile::TempDir {
    let system = tempfile::tempdir().unwrap();
    write(system.path(), files);
    system
}

#[test]
fn a_user_is_removed_also_when_another_program_makes_the_users() {
    let before = system(&[
        ("activate", "perl -w @/x-update.pl @/x-users-groups.json\n"),
        (
            "x-users-groups.json",
            r#"{"mutableUsers":true,"users":[{"name":"alice","hashedPassword":"x"},{"name":"bob"}]}"#,
        ),
    ]);

    let after = system(&[
        ("activate", "#!/bin/sh\n"),
        (
            "etc/systemd/system/userborn.service",
            "[Service]\nExecStart=@/bin/userborn @/x-userborn.json /etc\n",
        ),
        (
            "x-userborn.json",
            r#"{"groups":[],"users":[{"name":"alice"}]}"#,
        ),
    ]);

    assert_eq!(removed(before.path(), after.path()), ["bob"]);
    assert_eq!(removed(after.path(), before.path()), [""; 0]);
}

#[test]
fn unknown_users_are_not_called_removed() {
    let known = system(&[
        ("activate", "@/x-users-groups.json"),
        ("x-users-groups.json", r#"{"users":[{"name":"alice"}]}"#),
    ]);

    let unknown = system(&[("activate", "")]);

    assert_eq!(removed(known.path(), unknown.path()), [""; 0]);
}

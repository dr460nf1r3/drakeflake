use super::*;

#[test]
fn a_key_path_that_a_shell_would_split_or_expand_is_refused() {
    for path in [
        "/tmp/disk key",
        "/tmp/$HOME",
        "/tmp/a;reboot",
        "/tmp/`id`",
        "/",
        "tmp/a",
    ] {
        assert_eq!(
            remote_path(path),
            Err(BootstrapRefusal::RemotePath),
            "{path}"
        );
    }

    remote_path("/tmp/disk-1_a.key").unwrap();
}

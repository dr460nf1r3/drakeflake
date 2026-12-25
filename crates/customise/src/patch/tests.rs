use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const PATCH: &str = "--- a/main.c\n+++ b/main.c\n@@ -1 +1 @@\n-a\n+b\n";

#[test]
fn a_file_becomes_a_patch_with_a_safe_name() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("..my fix;.diff");
    std::fs::write(&file, PATCH).unwrap();

    let patch = read_patch(&file).unwrap();

    assert_eq!(patch.name.as_str(), "my-fix-.patch");
    assert_eq!(patch.text, PATCH);
}

#[test]
fn what_is_no_patch_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let read = |name: &str, bytes: &[u8]| {
        let file = dir.path().join(name);
        std::fs::write(&file, bytes).unwrap();
        read_patch(&file)
    };

    assert!(matches!(
        read("a", b"<html></html>"),
        Err(PatchError::NotAPatch)
    ));
    assert!(matches!(read("b", b"+++ b\n\0"), Err(PatchError::NotText)));
    assert!(matches!(
        read("c", b"+++ b\n\xff"),
        Err(PatchError::NotText)
    ));
    assert!(matches!(
        read("d", &vec![b'+'; MAX_PATCH_BYTES + 1]),
        Err(PatchError::TooLarge)
    ));
}

#[test]
fn a_download_only_uses_https_and_never_reads_an_option() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(&format!("{PATCH}\n200")))]);
    let url = "https://example.org/x/pull/7.patch?full=1";
    let patch = download_patch(&exec, url).unwrap();

    assert_eq!(patch.name.as_str(), "7.patch");
    assert_eq!(runner.calls()[0].arg_after("--"), Some(url));
    assert_eq!(runner.calls()[0].arg_after("--proto"), Some("=https"));

    for refused in [
        "http://example.org/a",
        "file:///etc/passwd",
        "-o",
        "https://a b",
    ] {
        assert!(matches!(
            download_patch(&exec, refused),
            Err(PatchError::Address)
        ));
    }
}

#[test]
fn a_failed_download_names_the_reason() {
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(failure("curl: (22) error: 404\n"))]);
    let error = download_patch(&exec, "https://example.org/a.patch").unwrap_err();

    assert_eq!(
        error.to_string(),
        "The patch cannot be downloaded: curl: (22) error: 404"
    );
}

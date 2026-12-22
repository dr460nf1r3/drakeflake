use super::*;

#[test]
fn messages_display_as_before() {
    let cases = [
        (
            ExecError::Failed("error: attribute missing".to_owned()),
            "error: attribute missing",
        ),
        (ExecError::Cancelled(None), "cancelled"),
        (
            ExecError::Cancelled(Some("nix".to_owned())),
            "nix was cancelled",
        ),
        (
            ExecError::TimedOut {
                program: "nix".to_owned(),
                after: Duration::from_mins(15),
            },
            "nix timed out after 900s",
        ),
    ];

    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
}

#[test]
fn only_the_cancelled_variant_is_cancelled() {
    assert!(ExecError::Cancelled(None).is_cancelled());
    assert!(!ExecError::Failed("cancelled".to_owned()).is_cancelled());
}

#[test]
fn only_the_timed_out_variant_is_a_timeout() {
    let timed_out = ExecError::TimedOut {
        program: "nix".to_owned(),
        after: Duration::from_secs(1),
    };

    assert!(timed_out.is_timeout());
    assert!(!ExecError::Cancelled(None).is_timeout());
}

#[test]
fn spawn_and_wait_errors_keep_the_os_error() {
    let missing = std::io::Error::from_raw_os_error(2);
    let error = ExecError::spawn("nix", &missing);

    assert_eq!(error.io_kind(), Some(ErrorKind::NotFound));
    assert_eq!(error.to_string(), format!("cannot run nix: {missing}"));

    let plain = ExecError::wait("nix", &std::io::Error::from(ErrorKind::Interrupted));

    assert_eq!(
        plain.to_string(),
        "waiting for nix failed: operation interrupted"
    );
}

#[test]
fn a_missing_working_directory_names_the_folder() {
    let error = ExecError::NotADirectory {
        program: "nix".to_owned(),
        dir: PathBuf::from("/gone"),
    };

    assert_eq!(
        error.to_string(),
        "cannot run nix: /gone is not a directory"
    );
    assert_eq!(error.io_kind(), None);
}

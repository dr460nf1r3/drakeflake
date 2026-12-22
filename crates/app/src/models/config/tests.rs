use std::path::PathBuf;

use super::*;

#[test]
fn a_kept_file_gets_the_advice_and_other_failures_do_not() {
    let broken = ConfigError::UnreadableExisting {
        path: PathBuf::from("/c/config.toml"),
        source: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
    };

    let message = save_failure(&broken);

    assert!(
        message.starts_with("Cannot save settings: /c/config.toml exists but cannot be read"),
        "{message}"
    );
    assert!(message.ends_with(". Fix or remove the file."), "{message}");

    let write = ConfigError::Write {
        path: PathBuf::from("/c/config.toml"),
        source: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
    };

    assert!(!save_failure(&write).contains("Fix or remove"));
}

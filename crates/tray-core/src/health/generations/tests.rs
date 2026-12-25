use core::time::Duration;
use std::os::unix::fs::symlink;

use super::*;

fn profiles(count: u32) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();

    for id in 1..=count {
        symlink(
            "/nix/store/gone",
            dir.path().join(format!("system-{id}-link")),
        )
        .unwrap();
    }

    symlink("system-1-link", dir.path().join("system")).unwrap();
    symlink("/nix/store/gone", dir.path().join("per-user-1-link")).unwrap();
    dir
}

#[test]
fn many_generations_older_than_a_week_are_counted() {
    let now = SystemTime::now();
    let later = now + Duration::from_hours(8 * 24);

    // Five stay as the newest ones, and one is the current one.
    assert_eq!(
        old_generations(&profiles(16).path().join("system"), later),
        10
    );
    assert_eq!(
        old_generations(&profiles(15).path().join("system"), later),
        0,
        "too few"
    );
    assert_eq!(
        old_generations(&profiles(16).path().join("system"), now),
        0,
        "too new"
    );
    assert_eq!(old_generations(Path::new("/nonexistent/system"), later), 0);
}

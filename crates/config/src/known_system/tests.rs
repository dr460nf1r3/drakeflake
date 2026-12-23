use super::*;

fn systems(running: &str, next_boot: &str) -> Systems {
    Systems {
        running: Some(PathBuf::from(running)),
        next_boot: Some(PathBuf::from(next_boot)),
    }
}

#[test]
fn only_a_system_the_app_never_saw_is_news() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("known-system");
    let seen = systems("/nix/store/a", "/nix/store/b");

    assert!(!seen.is_news_to(&file), "nothing is known yet");

    seen.remember_in(&file).unwrap();

    assert!(!seen.is_news_to(&file));
    assert!(!systems("/nix/store/b", "/nix/store/b").is_news_to(&file));
    assert!(systems("/nix/store/c", "/nix/store/c").is_news_to(&file));

    let unreadable = Systems {
        running: None,
        next_boot: None,
    };

    assert!(!unreadable.is_news_to(&file));
}

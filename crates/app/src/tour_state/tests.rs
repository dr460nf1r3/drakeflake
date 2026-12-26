use super::*;

fn halfway() -> Progress {
    Progress {
        status: Status::Running,
        step: "stage".to_owned(),
        target: "/flake#alpha".to_owned(),
        option: "programs.htop.enable".to_owned(),
        specialisation: "gaming".to_owned(),
        staged: true,
    }
}

#[test]
fn an_interrupted_tour_is_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing/tour.json");

    assert_eq!(load_from(&path), Progress::default());

    save_to(&halfway(), &path).unwrap();
    assert_eq!(load_from(&path), halfway());
}

#[test]
fn a_file_that_cannot_be_used_offers_the_tour_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tour.json");

    for text in [
        "{unclosed",
        r#"{"status": "done"}"#,
        r#"{"version": 2, "status": "done"}"#,
        r#"{"version": 1, "status": "paused"}"#,
    ] {
        std::fs::write(&path, text).unwrap();
        assert_eq!(load_from(&path), Progress::default(), "{text}");
    }
}

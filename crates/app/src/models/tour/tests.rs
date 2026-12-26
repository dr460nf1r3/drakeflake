mod recorded;

use serde_json::json;

use super::*;
use crate::tour_state::Status;

#[test]
fn the_next_start_knows_the_step() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("tour.json");
    let mut model = TourModel::at(file.clone());

    model.save(json!({ "status": "running", "step": "stage", "target": "/flake#alpha" }));

    let next = TourModel::at(file);
    assert_eq!(next.progress.status, Status::Running);
    assert_eq!(next.progress.step, "stage");
    assert_eq!(next.progress.target, "/flake#alpha");
}

#[test]
fn an_unknown_status_changes_nothing() {
    let mut model = TourModel::default();
    model.save(json!({ "status": "running", "step": "find" }));
    model.save(json!({ "status": "paused", "step": "stage" }));

    assert_eq!(model.progress.step, "find");
}

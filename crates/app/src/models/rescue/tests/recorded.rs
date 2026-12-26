use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut full = model();
    full.impact = Some(Box::new(recorded::impact(None)));
    reviewed(&mut full, "2222222222");

    let bare = RescueModel::default();
    let mut unknown = found();
    unknown.started = None;
    unknown.default = None;
    unknown.saves.clear();
    unknown.others.clear();
    unknown.commits = None;
    let mut without_record = RescueModel::default();
    load(&mut without_record, Some(unknown));

    recorded::check(
        "rescue",
        &[
            ("state", full.state()),
            ("state", without_record.state()),
            ("state", bare.state()),
            ("impact", full.impact()),
            ("impact", bare.impact()),
            ("review", full.review()),
        ],
    );
}

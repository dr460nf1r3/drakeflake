use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    recorded::check("tour", &[("progress", TourModel::default().progress())]);
}

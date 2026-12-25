use serde_json::json;

use super::*;
use crate::models::recorded;
use crate::window_state::Geometry;

#[test]
fn the_model_is_recorded() {
    let model = SettingsModel::default();
    let unknown = json!(Geometry::default());

    recorded::check(
        "settings",
        &[
            ("tray_settings", model.tray_settings()),
            ("window_geometry", json!(Geometry::placed(10, 20, 800, 600))),
            ("window_geometry", unknown),
        ],
    );
}

use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = ConsoleModel::default();

    for conflict in [
        HomeConflict::InTheWay("/home/alice/.bashrc".to_owned()),
        HomeConflict::BackupExists("/home/alice/.profile.backup".to_owned()),
        HomeConflict::LinkInTheWay("/home/alice/.config/app".to_owned()),
    ] {
        post(&mut model, ConsoleMsg::HomeConflict(Some(conflict)));
    }

    recorded::check("console", &[("conflicts", model.conflicts())]);
}

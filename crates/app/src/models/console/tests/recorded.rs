use super::explanation::{explain, traced};
use super::*;
use crate::hub::explain::ExplainMsg;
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

    let mut examples = vec![
        ("conflicts", model.conflicts()),
        ("explanations", model.explanations()),
    ];

    for explained in recorded::explained() {
        explain(
            &mut model,
            ExplainMsg::Run(Some(Box::new(explained.clone()))),
        );
        explain(&mut model, ExplainMsg::Load(None));
        explain(&mut model, ExplainMsg::Load(Some(Box::new(explained))));
        traced(&mut model, Some(vec![recorded::location()]));
        examples.push(("explanations", model.explanations()));
    }

    recorded::check("console", &examples);
}

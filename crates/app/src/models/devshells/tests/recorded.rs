use drakeflake_flake::shell_installable;

use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut fixture = Fixture::new();
    let without = fixture.model.view();
    let folder = fixture.folder("project");
    std::fs::write(format!("{folder}/.envrc"), "use flake\n").unwrap();
    fixture.model.add(folder);

    assert!(shell_installable("odd\"name").is_none());
    fixture.model.shells = Some(Shells {
        shells: vec![
            shell("default"),
            Shell {
                name: "odd\"name".to_owned(),
                facts: Err("does not evaluate".to_owned()),
                listed: Err("another form".to_owned()),
            },
        ],
        other_platforms: 2,
    });
    fixture.model.plan = Some(plan(true));
    fixture.model.stage = Stage::Broken("no".to_owned());

    let view = recorded::moved(
        &fixture.model.view(),
        &fixture.dir.path().canonicalize().unwrap(),
    );

    recorded::check("devshells", &[("view", view), ("view", without)]);
}

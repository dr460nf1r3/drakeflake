use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = SearchModel {
        query: "ssh".to_owned(),
        ..SearchModel::default()
    };

    let hit = FlakeHit {
        file: "/flake/hosts/alpha.nix".to_owned(),
        display: "hosts/alpha.nix".to_owned(),
        line: 12,
        kind: drakeflake_validate::HitKind::Attribute.into(),
        path: "services.openssh.enable".to_owned(),
        snippet: "services.openssh.enable = true;".to_owned(),
    };

    let reply = model.request.pretend((), Ok((1, vec![hit])));
    model.handle(SearchMsg::Flake(reply));

    recorded::check("search", &[("flake_hits", model.flake_hits())]);
}

use super::super::*;
use super::target;

#[test]
fn another_target_resets_the_models_that_describe_one() {
    let hub = Arc::new(Hub::default());
    let load = |host: &str| {
        start(
            &hub,
            LoadRequest {
                flake: "/nonexistent-flake".to_owned(),
                preferred_host: Some(host.to_owned()),
                preferred_kind: None,
                managed_setting: None,
                cache_use: CacheUse::Reuse,
            },
        );
    };

    let resets = || {
        [
            matches!(
                hub.mail.changes.take().as_slice(),
                [ChangesMsg::Reset(Staged::Drop)]
            ),
            matches!(
                hub.mail.persistence.take().as_slice(),
                [PersistenceMsg::Reset]
            ),
            matches!(hub.mail.images.take().as_slice(), [ImagesMsg::Reset]),
            matches!(hub.mail.secrets.take().as_slice(), [SecretsMsg::Reset]),
            matches!(hub.mail.upgrade.take().as_slice(), [UpgradeMsg::Reset]),
            matches!(hub.mail.checkup.take().as_slice(), [CheckupMsg::Reset]),
        ]
    };

    hub.session()
        .update(|state| state.target = Some(target("/nonexistent-flake", "alpha")));

    load("alpha");
    load("alpha");
    assert!(matches!(
        hub.mail.changes.take().as_slice(),
        [
            ChangesMsg::Reset(Staged::Keep),
            ChangesMsg::Reset(Staged::Keep)
        ]
    ));
    assert_eq!(resets(), [false; 6]);

    load("beta");
    assert_eq!(resets(), [true; 6]);
}

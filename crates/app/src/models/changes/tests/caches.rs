use drakeflake_state::ManagedOption;

use super::model_with_managed;
use crate::hub::caches::{KEYS, SUBSTITUTERS};

const ADDRESS: &str = "https://nix-community.cachix.org";
const KEY: &str = "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs=";

#[test]
fn a_cache_is_added_to_the_ones_already_staged() {
    let mut model = model_with_managed();

    assert_eq!(
        model.stage_cache("https://cache.example.org".to_owned(), KEY.to_owned()),
        ""
    );
    assert_eq!(
        model.stage_cache(ADDRESS.to_owned(), format!("  {KEY}\n")),
        ""
    );

    assert_eq!(
        model.staged_input(SUBSTITUTERS.to_owned()),
        format!("https://cache.example.org\n{ADDRESS}")
    );
    assert_eq!(model.staged_input(KEYS.to_owned()), KEY);
}

#[test]
fn a_cache_without_a_valid_key_stages_nothing() {
    let mut model = model_with_managed();

    for (address, key) in [
        (ADDRESS, ""),
        (ADDRESS, "nix-community.cachix.org-1:short="),
        ("http://cache.example.org", KEY),
    ] {
        assert_ne!(model.stage_cache(address.to_owned(), key.to_owned()), "");
    }

    assert_eq!(model.option_state(SUBSTITUTERS.to_owned()), "");
    assert_eq!(model.option_state(KEYS.to_owned()), "");
}

#[test]
fn caches_kept_for_one_host_are_not_rewritten() {
    let mut model = model_with_managed();
    model.managed.options.insert(
        KEYS.into(),
        ManagedOption {
            host: Some("alpha".into()),
            ..ManagedOption::typed("list of string", KEY)
        },
    );

    let error = model.stage_cache(ADDRESS.to_owned(), KEY.to_owned());
    assert!(error.contains(KEYS), "{error}");
    assert_eq!(model.option_state(SUBSTITUTERS.to_owned()), "");
}

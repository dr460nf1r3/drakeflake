use std::collections::{BTreeMap, HashSet};

use serde_json::json;

use super::*;

fn drivers(input: &str, evaluated: &Value) -> Now {
    let option = "services.xserver.videoDrivers";
    let state = ManagedState::default();

    let wanted = Wanted {
        known: Known {
            option: option.into(),
            type_name: "list of string".to_owned(),
            read: option.into(),
            default: Some("[\n  \"modesetting\"\n  \"fbdev\"\n]".to_owned()),
        },
        input: input.to_owned(),
        mode: InputMode::Typed,
    };

    let config = Config {
        values: &[(option.into(), evaluated.clone())].into(),
        files: &BTreeMap::new(),
        installed: &HashSet::new(),
        installed_home: &[],
        saved: &state,
        plan: &state,
    };

    now(&wanted, &config)
}

#[test]
fn a_value_replaces_the_default_of_a_list() {
    let default = json!(["modesetting", "fbdev"]);

    assert_eq!(drivers("nvidia", &default).result, "nvidia");
    assert_eq!(drivers("fbdev\nnvidia", &default).adds, "fbdev\nnvidia");
    assert!(drivers("fbdev", &default).fits);
}

#[test]
fn a_value_joins_a_list_that_is_set() {
    let set = json!(["amdgpu"]);

    assert_eq!(drivers("nvidia", &set).result, "amdgpu, nvidia");
    assert_eq!(drivers("amdgpu\nnvidia", &set).adds, "nvidia");
}

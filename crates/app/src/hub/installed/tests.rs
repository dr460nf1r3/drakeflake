use core::time::Duration;

use drakeflake_exec::ExecError;
use drakeflake_exec::testing::success;

use super::*;
use crate::hub::fleet::Reload;
use crate::hub::test_support::{local_target, reloading_hub};

const PROFILE_LIST: &str = r#"{"version": 3, "elements": {"vim": {"storePaths": ["/nix/store/4c7jh9b6mws4v7m978iil3hg3w5jy2ab-vim-9.1"]}}}"#;

/// The profile is no part of the flake, and an empty list says that nothing was installed by hand.
#[test]
fn a_reload_keeps_the_packages_installed_by_hand() {
    let hub = reloading_hub(
        local_target(Path::new("/flake")),
        Reload::SameFlake,
        |call| {
            if call.is_cancelled() {
                Err(ExecError::Cancelled(None))
            } else {
                Ok(success(PROFILE_LIST))
            }
        },
    );

    load_by_hand(&hub);

    let messages = hub.mail.installed.wait_take(Duration::from_secs(10));
    let [InstalledMsg::ByHand(found)] = messages.as_slice() else {
        panic!("no list of the profile: {messages:?}");
    };

    assert_eq!(found[0].element, "vim");
}

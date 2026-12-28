use core::time::Duration;
use std::sync::Arc;

use drakeflake_closure::{DevShells, Retention};
use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_flake::Nix;
use drakeflake_render::OptionName;
use drakeflake_state::ManagedState;

use super::super::cleanup::{CleanupRequest, Optimise};
use super::super::generations::GenerationAction;
use super::super::{Answer, Hub, Mode, SystemMsg, test_support, try_package};
use super::{
    Finished, copied_hub_target, current_generation, hub_target, lifecycle_target, poll,
    read_console, record_generation, recorded_generation, running_generation, vm_guest,
    wait_for_finish, wait_for_formats,
};
use crate::hub::{apply, cleanup, generations, images, rebuild};

fn assert_compares(hub: &Arc<Hub>, generation: u32) {
    generations::act(hub, generation, GenerationAction::Compare).unwrap();
    let compared =
        wait_for_finish(hub, Duration::from_mins(10)).expect("the compare never finished");

    assert!(
        compared.ok,
        "the compare failed: {}",
        compared.console.join("\n")
    );
}

#[test]
#[ignore = "needs DRAKEFLAKE_TEST_FLAKE and DRAKEFLAKE_TEST_HOST with network"]
fn vm_build_tool_hello() {
    let target = hub_target();

    let paths = try_package::build_tool(&Nix::system(), &target, "hello").unwrap();
    assert!(!paths.is_empty(), "no output paths for hello");
    assert!(
        paths.iter().all(|path| path.join("bin/hello").is_file()),
        "{paths:?}"
    );
}

#[test]
#[ignore = "needs DRAKEFLAKE_TEST_FLAKE and DRAKEFLAKE_TEST_HOST with network"]
fn vm_image_formats_hub() {
    let target = hub_target();

    let hub = test_support::hub_with(Some(target.clone()));

    assert!(
        hub.capabilities().images,
        "images need a NixOS host on NixOS"
    );

    drakeflake_flake::eval_value(
        &Nix::system(),
        &target,
        &OptionName::from("networking.hostName"),
    )
    .unwrap();

    _ = images::load_image_formats(&hub, Some(target.host.to_string()));
    let formats = wait_for_formats(&hub, Duration::from_mins(10))
        .expect("no image formats arrived")
        .unwrap();

    assert!(!formats.is_empty(), "no image formats for {}", target.host);
}

#[test]
#[ignore = "needs DRAKEFLAKE_TEST_FLAKE and DRAKEFLAKE_TEST_HOST with network"]
fn vm_apply_save_restore() {
    let (target, _copy) = copied_hub_target();

    let hub = test_support::hub_with(Some(target));

    hub.set_layout(LayoutConfig {
        mode: LayoutMode::Single,
        ..LayoutConfig::default()
    });

    let mut first = ManagedState::default();
    first.packages.insert("hello".into());
    apply::start(&hub, first, Mode::Save).unwrap();
    let first_apply =
        wait_for_finish(&hub, Duration::from_mins(10)).expect("the first apply never finished");

    assert!(
        first_apply.ok,
        "the first apply failed: {}",
        first_apply.console.join("\n")
    );

    assert!(
        first_apply.backup.is_none(),
        "nothing to back up on a fresh flake"
    );

    let managed = hub.managed_file().unwrap();
    let saved = std::fs::read_to_string(&managed).unwrap();
    assert!(saved.contains("hello"), "{saved}");

    let mut second = ManagedState::default();
    second.packages.insert("cowsay".into());
    apply::start(&hub, second, Mode::Save).unwrap();
    let second_apply =
        wait_for_finish(&hub, Duration::from_mins(10)).expect("the second apply never finished");

    assert!(
        second_apply.ok,
        "the second apply failed: {}",
        second_apply.console.join("\n")
    );

    let backup = second_apply
        .backup
        .expect("the second save backs up the first");

    apply::restore(&hub, backup).unwrap();
    let restored =
        wait_for_finish(&hub, Duration::from_mins(10)).expect("the restore never finished");

    assert!(
        restored.ok,
        "the restore failed: {}",
        restored.console.join("\n")
    );

    assert_eq!(std::fs::read_to_string(&managed).unwrap(), saved);
}

#[test]
#[ignore = "needs NixOS generations"]
fn vm_generations_compare() {
    let hub = test_support::hub_with(None);
    if !hub.capabilities().generations {
        return;
    }

    let current = current_generation().expect("generations are supported but none is current");

    assert_compares(&hub, current);
}

#[test]
#[ignore = "first switch of the test VM (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_lifecycle_step1_switch() {
    if !vm_guest() {
        return;
    }

    let target = hub_target();

    let hub = test_support::hub_with(Some(target));

    assert!(
        current_generation().is_none(),
        "the test VM already has generations"
    );

    rebuild::start(&hub, Mode::Switch).unwrap();

    if let Some(switched) = wait_for_finish(&hub, Duration::from_mins(45)) {
        assert!(
            switched.ok,
            "the switch failed: {}",
            switched.console.join("\n")
        );
    }
}

#[test]
#[ignore = "compares the first generation (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_lifecycle_step2_compare() {
    if !vm_guest() {
        return;
    }

    let hub = test_support::hub_with(None);

    let first = current_generation().expect("no generation after the switch");

    assert_compares(&hub, first);

    record_generation("first", first);
}

#[test]
#[ignore = "second switch of the test VM (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_lifecycle_step3_second_switch() {
    if !vm_guest() {
        return;
    }

    let second_target = lifecycle_target();

    let hub = test_support::hub_with(Some(second_target));

    rebuild::start(&hub, Mode::Switch).unwrap();

    if let Some(switched) = wait_for_finish(&hub, Duration::from_mins(45)) {
        assert!(
            switched.ok,
            "the second switch failed: {}",
            switched.console.join("\n")
        );
    }
}

#[test]
#[ignore = "checks the second generation (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_lifecycle_step4_verify() {
    if !vm_guest() {
        return;
    }

    let first = recorded_generation("first").expect("no first generation recorded");
    let second = current_generation().expect("no generation after the second switch");
    assert_ne!(second, first, "the second switch changed nothing");

    record_generation("second", second);
}

#[test]
#[ignore = "rolls back the test VM (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_lifecycle_step5_rollback() {
    if !vm_guest() {
        return;
    }

    let first = recorded_generation("first").expect("no first generation recorded");

    let hub = test_support::hub_with(None);

    generations::act(&hub, first, GenerationAction::Switch).unwrap();

    if let Some(rolled_back) = wait_for_finish(&hub, Duration::from_mins(20)) {
        assert!(
            rolled_back.ok,
            "the rollback failed: {}",
            rolled_back.console.join("\n")
        );
    }
}

#[test]
#[ignore = "checks the rollback (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_lifecycle_step6_verify() {
    if !vm_guest() {
        return;
    }

    let first = recorded_generation("first").expect("no first generation recorded");

    let hub = test_support::hub_with(None);

    assert_eq!(
        current_generation().expect("no current generation after the rollback"),
        first,
        "the rollback did not return to generation {first}"
    );

    assert_eq!(
        running_generation(),
        Some(first),
        "the rollback did not activate generation {first}"
    );

    assert_compares(&hub, first);
}

fn switch_guarded(answer: Answer) -> Finished {
    let hub = test_support::hub_with(Some(lifecycle_target()));
    rebuild::start(&hub, Mode::Guard).unwrap();

    let mut console = Vec::new();
    let asked = poll(Duration::from_mins(45), || {
        read_console(&hub, &mut console);

        hub.mail.system.take().into_iter().find(|message| {
            matches!(
                message,
                SystemMsg::GuardWaits(_)
                    | SystemMsg::Finished {
                        outcome: _,
                        backup: _,
                        commit: _,
                    }
            )
        })
    });

    assert!(
        matches!(asked, Some(SystemMsg::GuardWaits(_))),
        "the safety timer never asked: {}",
        console.join("\n")
    );

    hub.answer(answer);
    wait_for_finish(&hub, Duration::from_mins(10)).expect("the switch never finished")
}

#[test]
#[ignore = "switches the test VM with a safety timer (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_lifecycle_step7_safety_timer() {
    if !vm_guest() {
        return;
    }

    let before = current_generation().expect("no current generation after the rollback");

    let refused = switch_guarded(Answer::No);
    assert!(!refused.ok, "going back counts as a success");
    assert_eq!(running_generation(), Some(before), "it did not go back");
    assert_eq!(current_generation(), Some(before), "the boot entry changed");

    let kept = switch_guarded(Answer::Yes);
    assert!(kept.ok, "keeping failed: {}", kept.console.join("\n"));
    let after = current_generation().expect("no current generation after keeping");
    assert_ne!(after, before, "the kept system is not the default at boot");
    assert_eq!(running_generation(), Some(after), "another system runs");
}

#[test]
#[ignore = "cleans the test VM (needs DRAKEFLAKE_VM_GUEST=1)"]
fn vm_cleanup_keep_all() {
    if !vm_guest() {
        return;
    }

    let hub = test_support::hub_with(None);

    let before = current_generation().expect("no current generation in the VM");
    cleanup::clean_up(
        &hub,
        CleanupRequest {
            retention: Retention {
                keep: 100,
                days: 36500,
            },
            shells: DevShells::Keep,
            optimise: Optimise::Skip,
        },
    )
    .unwrap();
    let cleaned =
        wait_for_finish(&hub, Duration::from_mins(30)).expect("the cleanup never finished");

    assert!(
        cleaned.ok,
        "the cleanup failed: {}",
        cleaned.console.join("\n")
    );

    assert_eq!(
        current_generation().expect("no current generation after the cleanup"),
        before,
        "the cleanup removed the current generation"
    );
}

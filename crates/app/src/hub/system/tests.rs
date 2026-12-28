use core::time::Duration;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_closure::SYSTEM_PROFILE;
use drakeflake_exec::unix_now;
use drakeflake_file::Elevation;
use drakeflake_flake::{SystemKind, Target};
use drakeflake_plan::exit;
use drakeflake_plan::guard::WAITING;

use super::darwin::{
    DARWIN_SWITCH_SCRIPT, activation_command as darwin_activation, confirm,
    switch_generation_command,
};
use super::nixos::{
    activate_guarded, activation_command as nixos_activation, announcement, asks,
    rebuild_tool_command, rollback_args,
};
use super::*;
use crate::hub::argv::arg;
use crate::hub::test_support::{console_lines, texts};
use crate::hub::{Answer, ConsoleMsg, Hub, SystemMsg};

fn modern(program: Option<&str>) -> NhElevation<'_> {
    NhElevation {
        program: program.map(Path::new),
        features: NhFeatures {
            elevation_strategy: true,
            diff: true,
            no_direnv: true,
        },
    }
}

fn words(items: &[&str]) -> Vec<OsString> {
    items.iter().map(arg).collect()
}

#[test]
fn the_kind_picks_the_names() {
    assert_eq!(System::from(SystemKind::NixOs), System::NixOs);
    assert_eq!(System::from(SystemKind::Darwin), System::Darwin);
    assert_eq!(System::native(), System::from(SystemKind::native()));

    assert_eq!(
        (
            System::NixOs.nh_subcommand(),
            System::NixOs.rebuild_program()
        ),
        ("os", "nixos-rebuild")
    );
    assert_eq!(
        (
            System::Darwin.nh_subcommand(),
            System::Darwin.rebuild_program()
        ),
        ("darwin", "darwin-rebuild")
    );
}

#[test]
fn nh_features_come_from_one_help_text() {
    let help = "Options:\n  --diff <WHEN>\n  --elevation-strategy <STRATEGY>\n";

    assert_eq!(
        NhFeatures::from_help(help),
        NhFeatures {
            elevation_strategy: true,
            diff: true,
            no_direnv: false,
        }
    );
    assert_eq!(NhFeatures::from_help("--ask"), NhFeatures::default());
}

#[test]
fn review_arguments_per_system() {
    assert_eq!(
        texts(&System::NixOs.review_args(
            Path::new("/etc/nixos"),
            "laptop",
            Mode::Switch,
            modern(Some("/run/wrappers/bin/pkexec"))
        ))
        .join(" "),
        "os switch /etc/nixos --hostname laptop --ask --elevation-strategy /run/wrappers/bin/pkexec"
    );
    assert!(
        !System::NixOs
            .review_args(Path::new("/etc/nixos"), "laptop", Mode::Test, modern(None))
            .contains(&arg("--elevation-strategy"))
    );
    assert_eq!(
        texts(&System::Darwin.review_args(
            Path::new("/etc/nix-darwin"),
            "macbook",
            Mode::Switch,
            modern(Some("/usr/bin/sudo"))
        ))
        .join(" "),
        "darwin switch /etc/nix-darwin --hostname macbook --ask --elevation-strategy /usr/bin/sudo"
    );
}

#[test]
fn nixos_activates_through_the_helper() {
    let elevation = Elevation::Pkexec(PathBuf::from("/run/wrappers/bin/pkexec"));

    assert_eq!(
        nixos_activation(
            &elevation,
            Path::new("/lib/drakeflake-helper"),
            Mode::Boot,
            Path::new("/nix/store/abc-nixos-system")
        ),
        words(&[
            "/run/wrappers/bin/pkexec",
            "/lib/drakeflake-helper",
            "activate",
            "boot",
            "/nix/store/abc-nixos-system"
        ])
    );
    assert_eq!(
        rebuild_tool_command(
            &elevation,
            Path::new("/nix/store/abc/bin/nixos-rebuild"),
            Mode::Test,
            "/etc/nixos#laptop"
        ),
        words(&[
            "/run/wrappers/bin/pkexec",
            "/nix/store/abc/bin/nixos-rebuild",
            "test",
            "--flake",
            "/etc/nixos#laptop"
        ])
    );
    assert_eq!(
        texts(&rollback_args(7, modern(Some("/usr/bin/sudo")))).join(" "),
        "os rollback --to 7 --elevation-strategy /usr/bin/sudo"
    );
    assert_eq!(
        texts(&rollback_args(7, modern(None))).join(" "),
        "os rollback --to 7"
    );
    assert_eq!(
        texts(&rollback_args(
            7,
            NhElevation {
                program: Some(Path::new("/usr/bin/sudo")),
                features: NhFeatures::default(),
            }
        ))
        .join(" "),
        "os rollback --to 7",
        "an older nh does not know the option"
    );
}

#[test]
fn only_run0_names_its_time_limit() {
    let run0 = Elevation::Run0("/bin/run0".into());
    let pkexec = Elevation::Pkexec("/bin/pkexec".into());

    assert!(asks(Some(&run0)).contains("25 seconds"));
    assert_eq!(asks(Some(&pkexec)), asks(None));
}

#[test]
fn a_system_for_the_next_boot_is_not_said_to_be_activated() {
    let pkexec = Elevation::Pkexec("/bin/pkexec".into());

    assert_eq!(
        announcement("the system", Mode::Boot, &pkexec),
        "Making the system the default at boot (asks for administrator rights)…"
    );
    assert!(announcement("the system", Mode::Test, &pkexec).starts_with("Activating the system"));
}

#[test]
fn darwin_switch_needs_one_elevation() {
    let elevation = Elevation::MacDialog(PathBuf::from("/app/libexec/drakeflake-elevate"));

    assert_eq!(
        darwin_activation(
            &elevation,
            Path::new("/run/current-system/sw/bin/nix"),
            Path::new("/nix/store/abc-darwin-system"),
        ),
        words(&[
            "/app/libexec/drakeflake-elevate",
            "/bin/sh",
            "-c",
            DARWIN_SWITCH_SCRIPT,
            "sh",
            "/run/current-system/sw/bin/nix",
            "/nix/store/abc-darwin-system",
            SYSTEM_PROFILE,
        ]),
    );
    assert_eq!(
        switch_generation_command(
            &elevation,
            Path::new("/nix/store/abc/bin/darwin-rebuild"),
            3
        ),
        words(&[
            "/app/libexec/drakeflake-elevate",
            "/nix/store/abc/bin/darwin-rebuild",
            "--switch-generation",
            "3"
        ])
    );

    for fragment in [
        "\"$1\"",
        "\"$2\"",
        "\"$3\"",
        "--no-link",
        "--profile",
        "darwin-rebuild\" activate",
        "HOME=/var/root",
    ] {
        assert!(
            DARWIN_SWITCH_SCRIPT.contains(fragment),
            "the switch script lost {fragment}"
        );
    }
}

#[test]
fn darwin_rebuild_review_and_generations_only_switch() {
    let hub = Arc::new(Hub::default());
    let run = Exclusive::detached(&hub);
    let target = Target {
        flake: "/etc/nix-darwin".to_owned(),
        host: "macbook".into(),
        kind: SystemKind::Darwin,
    };

    let generation = Generation {
        id: 1,
        path: PathBuf::from("/nix/store/abc-system"),
        date: None,
        version: None,
        kernel: None,
        specialisations: Vec::new(),
        current: false,
        running: false,
        running_specialisation: None,
        booted: false,
    };

    assert_eq!(
        System::Darwin.rebuild(
            &run,
            Rebuild {
                installable: "/etc/nix-darwin#macbook",
                system: System::Darwin,
                mode: Mode::Test,
                flake_dir: Path::new("/"),
            }
        ),
        Outcome::Failed
    );
    assert_eq!(
        System::Darwin.review(&run, &target, Mode::Test, Path::new("/")),
        Outcome::Failed
    );
    assert_eq!(
        System::Darwin.activate_generation(&run, &generation, Mode::Boot),
        Outcome::Failed
    );
    assert_eq!(
        console_lines(&hub),
        vec!["nix-darwin hosts can only be switched."; 3],
    );
}

/// Stands in for the helper: asks, and fails when the answer is not a yes. ssh asked before it.
fn guarded(answer: Answer) -> Outcome {
    let hub = Arc::new(Hub::default());
    hub.operations().pty().expect(true, false);
    let script = format!(
        "echo '{WAITING}'; printf 'Keep it? [y/N] '; read reply; [ \"$reply\" = y ] || exit {}",
        exit::WENT_BACK
    );

    let command = ["sh", "-c", &script].map(arg);

    std::thread::scope(|scope| {
        let run =
            scope.spawn(|| activate_guarded(&Exclusive::detached(&hub), &command, Path::new("/")));

        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline && !run.is_finished() {
            let waits = |message: &SystemMsg| matches!(message, SystemMsg::GuardWaits(until) if *until > unix_now());

            if hub.mail().system.take().iter().any(waits) {
                hub.answer(answer);
                break;
            }

            std::thread::sleep(Duration::from_millis(10));
        }

        run.join().unwrap()
    })
}

#[test]
fn the_safety_timer_passes_the_answer_on() {
    assert_eq!(guarded(Answer::Yes), Outcome::Succeeded);
    assert_eq!(guarded(Answer::No), Outcome::Cancelled);
}

#[test]
fn a_no_to_the_darwin_review_is_a_cancel_and_no_error() {
    for (answer, outcome, said) in [
        (Answer::Yes, Outcome::Succeeded, "Applying."),
        (Answer::No, Outcome::Cancelled, "Not applying."),
    ] {
        let hub = Arc::new(Hub::default());

        let (asked, mut messages) = std::thread::scope(|scope| {
            let run = scope.spawn(|| confirm(&Exclusive::detached(&hub), Path::new("/")));
            let deadline = Instant::now() + Duration::from_secs(20);
            let mut messages = Vec::new();

            while Instant::now() < deadline && !run.is_finished() {
                for message in hub.mail().console.take() {
                    if matches!(message, ConsoleMsg::Prompt(Some(_))) {
                        hub.answer(answer);
                    }

                    messages.push(message);
                }

                std::thread::sleep(Duration::from_millis(10));
            }

            (run.join().unwrap(), messages)
        });

        messages.extend(hub.mail().console.take());
        let shown = format!("{messages:?}");
        assert_eq!(asked, outcome);
        assert!(shown.contains(said) && !shown.contains("Failed"), "{shown}");
    }
}

#[test]
fn the_darwin_switch_turns_on_the_command_it_needs() {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = tempfile::tempdir().unwrap();
    let nix = dir.path().join("nix");
    std::fs::write(&nix, "#!/bin/sh\nprintf '%s ' \"$@\"\nexit 1\n").unwrap();
    std::fs::set_permissions(&nix, std::fs::Permissions::from_mode(0o755)).unwrap();

    let output = std::process::Command::new("/bin/sh")
        .args(["-c", DARWIN_SWITCH_SCRIPT, "sh"])
        .args([&nix, Path::new("/nix/store/abc"), Path::new("/profile")])
        .output()
        .unwrap();

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "--extra-experimental-features nix-command build --no-link --profile /profile /nix/store/abc "
    );
}

#[test]
#[ignore = "needs nh"]
fn vm_nh_feature_probe() {
    let nh = crate::hub::find_program("nh").expect("put nh on PATH");

    let features = System::NixOs.nh_features(&Context::system(), &nh);
    assert!(
        features.elevation_strategy,
        "expected a new nh with --elevation-strategy, update the guest"
    );
    assert!(
        System::Darwin.nh_features(&Context::system(), &nh).diff,
        "expected nh with --diff, update the guest"
    );
}

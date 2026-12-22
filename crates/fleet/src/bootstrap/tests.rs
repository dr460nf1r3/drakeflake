use core::net::IpAddr;

use super::*;

const FLAKE: &str = "/home/user/my flake";

fn alpha() -> NodeName {
    "alpha".parse().unwrap()
}

fn target() -> BootstrapTarget {
    BootstrapTarget::new("192.0.2.11", "root", DEFAULT_SSH_PORT).unwrap()
}

fn args_with(options: &BootstrapOptions, run: &PerRun) -> Result<Vec<String>, BootstrapRefusal> {
    bootstrap_args(&Bootstrap {
        flake_dir: Path::new(FLAKE),
        node: &alpha(),
        target: &target(),
        options,
        run,
    })
}

fn args(options: &BootstrapOptions) -> Vec<String> {
    args_with(options, &PerRun::default()).unwrap()
}

#[test]
fn the_defaults_pass_only_the_flake_target_and_host_keys() {
    assert_eq!(
        args(&BootstrapOptions::default()),
        [
            "--copy-host-keys",
            "--flake",
            ".#alpha",
            "--target-host",
            "root@192.0.2.11"
        ]
    );
}

fn flag_cases() -> Vec<(BootstrapOptions, Vec<&'static str>)> {
    vec![
        (
            BootstrapOptions {
                phases: vec![Phase::Install, Phase::Kexec, Phase::Install],
                ..BootstrapOptions::default()
            },
            vec!["--phases", "kexec,install"],
        ),
        (
            BootstrapOptions {
                build_on: BuildOn::Remote,
                ..BootstrapOptions::default()
            },
            vec!["--build-on", "remote"],
        ),
        (
            BootstrapOptions {
                build_on: BuildOn::Local,
                ..BootstrapOptions::default()
            },
            vec!["--build-on", "local"],
        ),
        (
            BootstrapOptions {
                substitute_on_destination: false,
                ..BootstrapOptions::default()
            },
            vec!["--no-substitute-on-destination"],
        ),
        (
            BootstrapOptions {
                print_build_logs: true,
                ..BootstrapOptions::default()
            },
            vec!["--print-build-logs"],
        ),
        (
            BootstrapOptions {
                show_trace: true,
                ..BootstrapOptions::default()
            },
            vec!["--show-trace"],
        ),
        (
            BootstrapOptions {
                debug: true,
                ..BootstrapOptions::default()
            },
            vec!["--debug"],
        ),
    ]
}

#[test]
fn each_option_adds_its_flag() {
    for (options, flags) in flag_cases() {
        let found = args(&options);
        let without_keys: Vec<&str> = found
            .iter()
            .map(String::as_str)
            .filter(|word| *word != "--copy-host-keys")
            .take(flags.len())
            .collect();

        assert_eq!(without_keys, flags, "{options:?} gave {found:?}");
    }

    let without_keys = BootstrapOptions {
        copy_host_keys: false,
        ..BootstrapOptions::default()
    };

    assert!(!args(&without_keys).contains(&"--copy-host-keys".to_owned()));
}

#[test]
fn a_hardware_config_is_written_inside_the_flake_only() {
    let facter = BootstrapOptions {
        hardware_config: HardwareConfig::NixosFacter,
        ..BootstrapOptions::default()
    };

    let inside = PerRun {
        hardware_path: format!("{FLAKE}/hosts/alpha/facter.json"),
        ..PerRun::default()
    };

    assert_eq!(
        args_with(&facter, &inside).unwrap()[..3],
        [
            "--generate-hardware-config".to_owned(),
            "nixos-facter".to_owned(),
            format!("{FLAKE}/hosts/alpha/facter.json"),
        ]
    );

    let generate = BootstrapOptions {
        hardware_config: HardwareConfig::NixosGenerateConfig,
        ..BootstrapOptions::default()
    };

    assert_eq!(
        args_with(&generate, &inside).unwrap()[1],
        "nixos-generate-config"
    );

    for outside in [
        "/etc/nixos/hardware-configuration.nix",
        "/home/user/my flake/../elsewhere.nix",
        "/home/user/my flakes/hardware.nix",
        FLAKE,
        "hosts/alpha/hardware.nix",
    ] {
        let run = PerRun {
            hardware_path: outside.to_owned(),
            ..PerRun::default()
        };

        assert_eq!(
            args_with(&facter, &run),
            Err(BootstrapRefusal::HardwareOutsideFlake),
            "{outside}"
        );
    }

    assert_eq!(
        args_with(&facter, &PerRun::default()),
        Err(BootstrapRefusal::HardwareWithoutPath)
    );

    // Without a backend the path stays unused.
    let stale = PerRun {
        hardware_path: "/etc/nixos/hardware-configuration.nix".to_owned(),
        ..PerRun::default()
    };

    assert_eq!(
        args_with(&BootstrapOptions::default(), &stale).unwrap(),
        args(&BootstrapOptions::default())
    );
}

#[test]
fn the_per_run_paths_and_options_come_in_their_own_flags() {
    let run = PerRun {
        hardware_path: String::new(),
        extra_files: "/home/user/alpha files".to_owned(),
        disk_keys: vec![
            DiskKey {
                remote: "/tmp/disk-1.key".to_owned(),
                local: "/home/user/keys/disk-1.key".to_owned(),
            },
            DiskKey {
                remote: "/tmp/disk-2.key".to_owned(),
                local: "/home/user/keys/disk-2.key".to_owned(),
            },
        ],
        kexec: "/home/user/kexec.tar.gz".to_owned(),
        ssh_options: vec!["ConnectTimeout=10".to_owned()],
        nix_options: vec![NixOption::new("max-jobs", "4").unwrap()],
    };

    let found = args_with(&BootstrapOptions::default(), &run).unwrap();

    assert_eq!(
        found,
        [
            "--copy-host-keys",
            "--extra-files",
            "/home/user/alpha files",
            "--disk-encryption-keys",
            "/tmp/disk-1.key",
            "/home/user/keys/disk-1.key",
            "--disk-encryption-keys",
            "/tmp/disk-2.key",
            "/home/user/keys/disk-2.key",
            "--kexec",
            "/home/user/kexec.tar.gz",
            "--ssh-option",
            "ConnectTimeout=10",
            "--option",
            "max-jobs",
            "4",
            "--flake",
            ".#alpha",
            "--target-host",
            "root@192.0.2.11",
        ]
    );
}

#[test]
fn hostile_per_run_values_are_refused() {
    let refused = |run: PerRun| args_with(&BootstrapOptions::default(), &run).unwrap_err();

    assert_eq!(
        refused(PerRun {
            extra_files: "files".to_owned(),
            ..PerRun::default()
        }),
        BootstrapRefusal::LocalPath("--extra-files")
    );
    assert_eq!(
        refused(PerRun {
            kexec: "/tmp/a\nb".to_owned(),
            ..PerRun::default()
        }),
        BootstrapRefusal::LocalPath("--kexec")
    );
    assert_eq!(
        refused(PerRun {
            disk_keys: vec![DiskKey {
                remote: "-rf".to_owned(),
                local: "/home/user/k".to_owned(),
            }],
            ..PerRun::default()
        }),
        BootstrapRefusal::RemotePath
    );

    for option in ["-oProxyCommand=x", "", "=value", "Name", "Bad\u{7}=x"] {
        assert_eq!(
            refused(PerRun {
                ssh_options: vec![option.to_owned()],
                ..PerRun::default()
            }),
            BootstrapRefusal::SshOption,
            "{option:?}"
        );
    }
}

#[test]
fn no_phase_and_a_quoted_attribute_name_are_refused() {
    let none = BootstrapOptions {
        phases: Vec::new(),
        ..BootstrapOptions::default()
    };

    assert_eq!(
        args_with(&none, &PerRun::default()),
        Err(BootstrapRefusal::NoPhase)
    );

    let quoted: NodeName = "al\"pha".parse().unwrap();
    let found = bootstrap_args(&Bootstrap {
        flake_dir: Path::new(FLAKE),
        node: &quoted,
        target: &target(),
        options: &BootstrapOptions::default(),
        run: &PerRun::default(),
    });

    assert_eq!(found, Err(BootstrapRefusal::NodeName));
}

#[test]
fn a_target_with_another_user_and_port_logs_in_as_typed() {
    let other = BootstrapTarget::new("[2001:db8::7]", "nixos", 2222).unwrap();
    let found = bootstrap_args(&Bootstrap {
        flake_dir: Path::new(FLAKE),
        node: &alpha(),
        target: &other,
        options: &BootstrapOptions::default(),
        run: &PerRun::default(),
    })
    .unwrap();

    assert_eq!(
        found[found.len() - 4..],
        ["--target-host", "nixos@2001:db8::7", "--ssh-port", "2222"]
    );

    BootstrapTarget::new("-oProxyCommand=x", "root", 22).unwrap_err();
    BootstrapTarget::new("192.0.2.11", "Root", 22).unwrap_err();
    BootstrapTarget::new("192.0.2.11", "root", 0).unwrap_err();
    BootstrapTarget::new("", "root", 22).unwrap_err();
}

#[test]
fn only_the_disko_phase_wipes_disks() {
    assert!(BootstrapOptions::default().wipes_disks());
    assert!(
        !BootstrapOptions {
            phases: vec![Phase::Kexec, Phase::Install],
            ..BootstrapOptions::default()
        }
        .wipes_disks()
    );
}

#[test]
fn booting_the_installer_alone_keeps_the_old_system() {
    let with = |phases: &[Phase]| BootstrapOptions {
        phases: phases.to_vec(),
        ..BootstrapOptions::default()
    };

    assert!(with(&[Phase::Disko]).replaces_system());
    assert!(with(&[Phase::Install]).replaces_system());
    assert!(!with(&[Phase::Kexec, Phase::Reboot]).replaces_system());
}

fn resolver(host: &str) -> Vec<IpAddr> {
    match host {
        "workstation" => vec!["192.0.2.50".parse().unwrap(), "127.0.0.2".parse().unwrap()],
        "beta.example" => vec!["192.0.2.12".parse().unwrap()],
        "me.example" => vec!["192.0.2.50".parse().unwrap()],
        "loop.example" => vec!["::1".parse().unwrap()],
        _ => Vec::new(),
    }
}

#[test]
fn a_target_that_is_this_machine_is_found() {
    let local = Some("workstation");

    for host in [
        "workstation",
        "WORKSTATION",
        "localhost",
        "127.0.0.1",
        "[::1]",
        "0.0.0.0",
        "192.0.2.50",
        "me.example",
        "loop.example",
    ] {
        assert!(is_local_target(host, local, &resolver), "{host}");
    }

    for host in ["192.0.2.11", "beta.example", "unknown.example"] {
        assert!(!is_local_target(host, local, &resolver), "{host}");
    }

    assert!(!is_local_target("192.0.2.50", None, &resolver));
}

#[test]
fn the_options_read_the_settings_spelling() {
    let read: BootstrapOptions = serde_json::from_value(serde_json::json!({
        "phases": ["kexec", "disko"],
        "build_on": "remote",
        "hardware_config": "nixos_facter",
    }))
    .unwrap();

    assert_eq!(read.phases, [Phase::Kexec, Phase::Disko]);
    assert_eq!(read.build_on, BuildOn::Remote);
    assert_eq!(read.hardware_config, HardwareConfig::NixosFacter);
    assert!(read.copy_host_keys);

    serde_json::from_value::<BootstrapOptions>(serde_json::json!({ "wipe": true })).unwrap_err();
}

use super::*;

const SYSTEM: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-26.05";
const OLDER: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha-26.05";
const RUNNING_KERNEL: &str = "/nix/store/2f5jdddtd0l2c1sta0p1thjp6rlm4ikn-linux-6.12.8/bzImage";

fn recorded(current: &str, booted_kernel: &str) -> String {
    format!(
        "@@drakeflake current
{current}
@@drakeflake profile
{SYSTEM}
@@drakeflake booted-kernel
{booted_kernel}
@@drakeflake current-kernel
/nix/store/2f5jdddtd0l2c1sta0p1thjp6rlm4ikn-linux-6.12.8/bzImage
@@drakeflake booted-initrd
/nix/store/3g6kfffvf1m3d2vbc1q2vikq7snn5jlp-initrd-linux-6.12.8/initrd
@@drakeflake current-initrd
/nix/store/3g6kfffvf1m3d2vbc1q2vikq7snn5jlp-initrd-linux-6.12.8/initrd
@@drakeflake booted-kernel-modules
@@drakeflake current-kernel-modules
@@drakeflake kernel
6.12.8
@@drakeflake uptime
93784.21 180000.12
@@drakeflake state
degraded
@@drakeflake failed
backup.service loaded failed failed Nightly backup
bad;name.service loaded failed failed Hostile
@@drakeflake version
{{\"configurationRevision\":\"4f2c1d0\",\"nixosVersion\":\"26.05.20261201.abcdef0\",\"nixpkgsRevision\":\"abcdef0123\"}}
@@drakeflake deployed
1797000000
@@drakeflake disk
Filesystem 1024-blocks Used Available Capacity Mounted on
/dev/vda1 20000000 15000000 5000000 75% /
/dev/vda1 20000000 15000000 5000000 75% /
@@drakeflake end
"
    )
}

fn parsed(current: &str, booted_kernel: &str) -> NodeStatus {
    NodeStatus::from_lines(recorded(current, booted_kernel).lines()).unwrap()
}

#[test]
fn recorded_output_fills_every_fact() {
    let status = parsed(SYSTEM, RUNNING_KERNEL);

    assert_eq!(status.current.as_ref().map(StorePath::as_str), Some(SYSTEM));
    assert_eq!(status.kernel.as_deref(), Some("6.12.8"));
    assert_eq!(status.uptime_seconds, Some(93_784));
    assert_eq!(status.state.as_deref(), Some("degraded"));
    assert_eq!(
        status
            .failed_units
            .iter()
            .map(UnitName::as_str)
            .collect::<Vec<_>>(),
        ["backup.service"]
    );
    assert_eq!(status.revision.as_deref(), Some("4f2c1d0"));
    assert_eq!(status.nixpkgs_revision.as_deref(), Some("abcdef0123"));
    assert_eq!(
        status.nixos_version.as_deref(),
        Some("26.05.20261201.abcdef0")
    );
    assert_eq!(status.deployed, Some(1_797_000_000));
    assert_eq!(status.root_free, Some(5_000_000));
    assert_eq!(status.nix_free, Some(5_000_000));
    assert_eq!(status.reboot, Reboot::NotNeeded);
    assert_eq!(status.test_live(), TestLive::NotLive);
}

#[test]
fn a_new_kernel_needs_a_reboot() {
    let status = parsed(
        SYSTEM,
        "/nix/store/9z9kgggwg2n4f3wcd2r3wjlr8top6kmq-linux-6.12.7/bzImage",
    );

    assert_eq!(status.reboot, Reboot::Needed);
}

#[test]
fn a_running_system_other_than_the_profile_is_a_test_deploy() {
    assert_eq!(parsed(OLDER, RUNNING_KERNEL).test_live(), TestLive::Live);
}

#[test]
fn missing_tools_leave_their_facts_unknown() {
    let status = NodeStatus::from_lines([
        "@@drakeflake current",
        "@@drakeflake kernel",
        "6.1.0",
        "@@drakeflake version",
        "not json",
    ])
    .unwrap();

    assert_eq!(status.current, None);
    assert_eq!(status.kernel.as_deref(), Some("6.1.0"));
    assert_eq!(status.revision, None);
    assert_eq!(status.reboot, Reboot::Unknown);
    assert_eq!(status.test_live(), TestLive::Unknown);
    assert_eq!(status.root_free, None);
}

/// `df` translates its header, and the header is no file system in any language.
#[test]
fn a_translated_df_header_is_no_file_system() {
    let status = NodeStatus::from_lines([
        "@@drakeflake disk",
        "Dateisystem 1024-Blöcke Benutzt Verfügbar Kapazität Eingehängt auf",
        "/dev/vda1 20000000 15000000 5000000 75% /",
        "/dev/vdb1 30000000 15000000 6000000 50% /nix",
    ])
    .unwrap();

    assert_eq!(status.root_free, Some(5_000_000));
    assert_eq!(status.nix_free, Some(6_000_000));
    assert!(STATUS_SCRIPT.contains("export LC_ALL=C\n"));
}

#[test]
fn output_without_sections_is_no_status() {
    assert_eq!(NodeStatus::from_lines(["", "Succeeded"]), None);
    assert_eq!(NodeStatus::from_lines([]), None);
}

#[test]
fn hostile_values_are_refused_or_kept_as_text() {
    let long = "x".repeat(10_000);
    let lines = [
        "@@drakeflake current",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-x/../../etc",
        "@@drakeflake state",
        "<b>running</b>\u{1b}[31m",
        "@@drakeflake kernel",
        long.as_str(),
    ];

    let status = NodeStatus::from_lines(lines).unwrap();

    assert_eq!(status.current, None);
    assert_eq!(status.state.as_deref(), Some("<b>running</b>"));
    assert_eq!(
        status.kernel.map(|kernel| kernel.chars().count()),
        Some(200)
    );
}

#[test]
fn script_reads_only_and_never_exits_255() {
    assert!(STATUS_SCRIPT.trim_end().ends_with("exit 0"));
    assert!(!STATUS_SCRIPT.contains("sudo"));

    for writer in ["rm ", "nix-env", "switch-to-configuration", "tee "] {
        assert!(!STATUS_SCRIPT.contains(writer), "{writer}");
    }

    let redirects: Vec<&str> = STATUS_SCRIPT
        .lines()
        .filter(|line| line.contains('>'))
        .collect();

    assert_eq!(redirects, ["exec 2>/dev/null"]);
}

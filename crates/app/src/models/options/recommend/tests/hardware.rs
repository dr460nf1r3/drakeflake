use super::*;

const MICROCODE: &str = "hardware.cpu.intel.updateMicrocode";
const FIRMWARE: &str = "hardware.enableRedistributableFirmware";
const ALL_FIRMWARE: &str = "hardware.enableAllFirmware";
const GRAPHICS: &str = "hardware.graphics.enable";
const LOGIN_SCREEN: &str = "services.displayManager.enable";
const VIDEO_DRIVERS: &str = "services.xserver.videoDrivers";
const BLUETOOTH: &str = "hardware.bluetooth.enable";
const FPRINTD: &str = "services.fprintd.enable";
const POWER_PROFILES: &str = "services.power-profiles-daemon.enable";
const TLP: &str = "services.tlp.enable";
const AUTO_CPUFREQ: &str = "services.auto-cpufreq.enable";
const TUNED: &str = "services.tuned.enable";
const FSTRIM: &str = "services.fstrim.enable";
const FWUPD: &str = "services.fwupd.enable";
const LIBVIRTD: &str = "virtualisation.libvirtd.enable";
const KERNEL_MODULES: &str = "boot.kernelModules";

/// A sign, the key and option it proposes, and the values that silence it.
type Case = (
    &'static str,
    &'static str,
    &'static str,
    Vec<(&'static str, Value)>,
);

/// What a fresh system says, with a login screen and virtual machines.
fn fresh() -> System {
    let off = [
        MICROCODE,
        FIRMWARE,
        ALL_FIRMWARE,
        GRAPHICS,
        BLUETOOTH,
        FPRINTD,
        POWER_PROFILES,
        TLP,
        AUTO_CPUFREQ,
        TUNED,
        FSTRIM,
        FWUPD,
    ];

    System {
        kind: LINUX,
        values: Values::new(),
        broken_docs: Vec::new(),
    }
    .off(off)
    .set(LOGIN_SCREEN, true)
    .set(LIBVIRTD, true)
    .set(VIDEO_DRIVERS, json!(["modesetting"]))
    .set(KERNEL_MODULES, json!(["loop"]))
}

fn checks(system: &System, signs: &[&str], touched: &[&str]) -> Value {
    system.model().hardware_checks(json!(signs), json!(touched))
}

/// A check that found nothing, one with a guide and one to stage.
pub fn every_form() -> Value {
    checks(&fresh().set(FSTRIM, true), &["trim", "nvidia", "vmx"], &[])
}

pub fn read_options() -> Value {
    fresh().model().hardware_options(json!(["real"]))
}

#[test]
fn each_sign_proposes_its_option_until_the_values_say_otherwise() {
    let on = |option| (option, json!(true));

    let cases: Vec<Case> = vec![
        ("intel", "microcode", MICROCODE, vec![on(MICROCODE)]),
        (
            "real",
            "firmware",
            FIRMWARE,
            vec![on(FIRMWARE), on(ALL_FIRMWARE)],
        ),
        ("graphics", "graphics", GRAPHICS, vec![on(GRAPHICS)]),
        ("bluetooth", "bluetooth", BLUETOOTH, vec![on(BLUETOOTH)]),
        ("fingerprint", "fingerprint", FPRINTD, vec![on(FPRINTD)]),
        (
            "battery",
            "power",
            POWER_PROFILES,
            vec![on(POWER_PROFILES), on(TLP), on(AUTO_CPUFREQ), on(TUNED)],
        ),
        ("trim", "trim", FSTRIM, vec![on(FSTRIM)]),
        ("uefi", "fwupd", FWUPD, vec![on(FWUPD)]),
        (
            "vmx",
            "kvm",
            KERNEL_MODULES,
            vec![(KERNEL_MODULES, json!(["kvm-intel"]))],
        ),
    ];

    for (sign, key, option, silenced_by) in cases {
        let shown = checks(&fresh(), &[sign], &[]);

        assert_eq!(shown[0]["key"], key, "{sign}");
        assert_eq!(shown[0]["state"], "stage", "{sign}");
        assert_eq!(shown[0]["option"], option, "{sign}");
        assert_eq!(checks(&fresh(), &[sign], &[option]), json!([]), "{sign}");
        assert_eq!(
            checks(&fresh().without(option), &[sign], &[]),
            json!([]),
            "{sign} without the option"
        );
        assert_eq!(
            checks(&fresh().unknown(option), &[sign], &[]),
            json!([]),
            "{sign} without a value"
        );

        for (other, value) in silenced_by {
            assert_eq!(
                checks(&fresh().set(other, value), &[sign], &[]),
                json!([{ "key": key, "state": "fine" }]),
                "{sign} with {other}"
            );
        }
    }
}

#[test]
fn a_module_is_staged_as_a_list_for_the_own_processor() {
    assert_eq!(
        checks(&fresh(), &["svm"], &[]),
        json!([{
            "key": "kvm",
            "state": "stage",
            "option": KERNEL_MODULES,
            "input": "[ \"kvm-amd\" ]",
            "mode": "expression",
        }])
    );
}

#[test]
fn a_check_that_is_not_about_this_system_says_nothing() {
    let headless = fresh().off([LOGIN_SCREEN, LIBVIRTD]);

    assert_eq!(checks(&headless, &["graphics", "vmx"], &[]), json!([]));
    assert_eq!(checks(&fresh(), &[], &[]), json!([]));
}

/// tuned is younger than the other power daemons.
#[test]
fn a_missing_alternative_does_not_stop_a_proposal() {
    let older = fresh().without(TUNED);
    assert_eq!(checks(&older, &["battery"], &[])[0]["state"], "stage");

    let evaluating = fresh().unknown(TLP);
    assert_eq!(checks(&evaluating, &["battery"], &[]), json!([]));
}

#[test]
fn an_nvidia_chip_leads_to_the_guide_until_its_driver_is_set() {
    assert_eq!(
        checks(&fresh(), &["nvidia"], &[]),
        json!([{ "key": "nvidia", "state": "guide" }])
    );

    let with_driver = fresh().set(VIDEO_DRIVERS, json!(["nvidia"]));
    assert_eq!(checks(&with_driver, &["nvidia"], &[])[0]["state"], "fine");
}

#[test]
fn only_the_options_of_the_signs_are_read() {
    let read = |signs: &[&str]| fresh().model().hardware_options(json!(signs));

    assert_eq!(read(&["real"]), json!([ALL_FIRMWARE, FIRMWARE]));
    assert_eq!(read(&[]), json!([]));
}

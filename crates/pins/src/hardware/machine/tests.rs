use super::*;

const INTEL: &str = "processor\t: 0\nvendor_id\t: GenuineIntel\nflags\t\t: fpu vme\n";

fn machine(vendor: &str, name: &str, version: &str, cpu_info: &str) -> Option<Machine> {
    let root = tempfile::tempdir().unwrap();
    let dmi = root.path().join(DMI);

    fs::create_dir_all(&dmi).unwrap();
    fs::create_dir_all(root.path().join("proc")).unwrap();
    fs::write(root.path().join(CPU_INFO), cpu_info).unwrap();

    for (file, text) in [
        ("sys_vendor", vendor),
        ("product_name", name),
        ("product_version", version),
    ] {
        fs::write(dmi.join(file), format!("{text}\n")).unwrap();
    }

    Machine::read(root.path())
}

#[test]
fn lenovo_writes_the_model_into_the_version() {
    let thinkpad = machine("LENOVO", "20L5CTO1WW", "ThinkPad T480", INTEL).unwrap();
    let dell = machine("Dell Inc.", "XPS 13 9310", "", INTEL).unwrap();

    assert_eq!(thinkpad.model, "ThinkPad T480");
    assert_eq!(thinkpad.cpu, Some(Cpu::Intel));
    assert_eq!(dell.model, "XPS 13 9310");
}

#[test]
fn a_virtual_machine_has_no_hardware() {
    let guest = "vendor_id\t: AuthenticAMD\nflags\t: fpu hypervisor sse\n";

    assert_eq!(machine("QEMU", "Standard PC", "", INTEL), None);
    assert_eq!(machine("LENOVO", "x", "ThinkPad T480", guest), None);
    assert_eq!(machine("", "", "", INTEL), None);
}

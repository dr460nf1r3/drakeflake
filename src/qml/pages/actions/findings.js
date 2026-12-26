.pragma library

// Findings of crates/hardware/src/compare.rs. A Rust test compares the keys.
function describe(finding) {
    switch (finding.key) {
    case "no-driver":
        return {
            title: withoutDriver(finding.kind),
            text: qsTranslate("HardwareCheck", "Linux found the device, but no driver takes care of it. It may need firmware, a newer kernel or a module that is not part of Linux. The PCI or USB id finds it in a search."),
            code: finding.id
        };
    case "missing-disk":
        return {
            title: qsTranslate("HardwareCheck", "The disk of %1 does not exist").arg(finding.point),
            text: qsTranslate("HardwareCheck", "The configuration mounts a disk that is not in this computer, so the next start can stop there. It may have been formatted again. Correct fileSystems in your hardware-configuration.nix."),
            code: finding.device
        };
    case "missing-swap":
        return {
            title: qsTranslate("HardwareCheck", "The swap of your configuration does not exist"),
            text: qsTranslate("HardwareCheck", "The start waits for this device and goes on without swap. Correct swapDevices in your hardware-configuration.nix."),
            code: finding.device
        };
    case "extra-mount":
        return {
            title: qsTranslate("HardwareCheck", "%1 is mounted, but not configured").arg(finding.point),
            text: qsTranslate("HardwareCheck", "It is gone after the next start, unless something else mounts it. Add it to fileSystems to keep it."),
            code: finding.device
        };
    case "extra-swap":
        return {
            title: qsTranslate("HardwareCheck", "A swap is in use, but not configured"),
            text: qsTranslate("HardwareCheck", "It is not used after the next start, unless something else turns it on. Add it to swapDevices to keep it."),
            code: finding.device
        };
    case "initrd-module":
        return {
            title: qsTranslate("HardwareCheck", "The module %1 is not in the initrd").arg(finding.module),
            text: qsTranslate("HardwareCheck", "nixos-generate-config adds it to boot.initrd.availableKernelModules on this computer. Without it, a disk on this controller cannot be found early in the start."),
            code: finding.module
        };
    }
}

function withoutDriver(kind) {
    const titles = {
        network: qsTranslate("HardwareCheck", "A network device has no driver"),
        graphics: qsTranslate("HardwareCheck", "A graphics chip has no driver"),
        sound: qsTranslate("HardwareCheck", "A sound device has no driver"),
        bluetooth: qsTranslate("HardwareCheck", "A Bluetooth adapter has no driver")
    };
    return titles[kind];
}

.pragma library

// Rust decides what is checked (models/options/recommend/hardware.rs) and has a test for the keys.
function describe(key) {
    switch (key) {
    case "microcode":
        return {
            title: qsTranslate("HardwareCheck", "Update the microcode of your processor"),
            text: qsTranslate("HardwareCheck", "Fixes errors and security holes of the processor at each start. Without it, the version from the mainboard firmware is used."),
            fine: qsTranslate("HardwareCheck", "microcode")
        };
    case "firmware":
        return {
            title: qsTranslate("HardwareCheck", "Install the firmware for your hardware"),
            text: qsTranslate("HardwareCheck", "Many Wi-Fi, Bluetooth and graphics chips do not work without files from linux-firmware. They are not open source, but may be redistributed."),
            fine: qsTranslate("HardwareCheck", "firmware files")
        };
    case "graphics":
        return {
            title: qsTranslate("HardwareCheck", "Turn on hardware graphics"),
            text: qsTranslate("HardwareCheck", "Your configuration starts a graphical session, but without the drivers that let programs draw with the graphics chip. The processor then draws everything."),
            fine: qsTranslate("HardwareCheck", "graphics drivers")
        };
    case "nvidia":
        return {
            title: qsTranslate("HardwareCheck", "Your NVIDIA chip runs without the driver of NVIDIA"),
            text: qsTranslate("HardwareCheck", "The right settings depend on the generation of the chip, on its license and on a second chip in a laptop. The guide says how to choose."),
            fine: qsTranslate("HardwareCheck", "the NVIDIA driver")
        };
    case "bluetooth":
        return {
            title: qsTranslate("HardwareCheck", "Turn on Bluetooth"),
            text: qsTranslate("HardwareCheck", "This computer has a Bluetooth adapter. Without the Bluetooth service no device can be connected."),
            fine: qsTranslate("HardwareCheck", "Bluetooth")
        };
    case "fingerprint":
        return {
            title: qsTranslate("HardwareCheck", "Turn on the fingerprint reader"),
            text: qsTranslate("HardwareCheck", "fprintd supports the reader in this computer. After you apply the change, add a finger with fprintd-enroll. Programs that use PAM then accept it, and sudo is one of them."),
            fine: qsTranslate("HardwareCheck", "the fingerprint reader")
        };
    case "power":
        return {
            title: qsTranslate("HardwareCheck", "Choose between power saving and performance"),
            text: qsTranslate("HardwareCheck", "Nothing manages the power use of this laptop. power-profiles-daemon offers power profiles, which desktops such as KDE Plasma and GNOME show next to the battery."),
            fine: qsTranslate("HardwareCheck", "power management")
        };
    case "trim":
        return {
            title: qsTranslate("HardwareCheck", "Trim your disk every week"),
            text: qsTranslate("HardwareCheck", "Your configuration turned the weekly trim off. It tells an SSD which blocks are free, which keeps it fast."),
            fine: qsTranslate("HardwareCheck", "weekly trim")
        };
    case "fwupd":
        return {
            title: qsTranslate("HardwareCheck", "Update the firmware of your devices"),
            text: qsTranslate("HardwareCheck", "fwupd finds updates for the mainboard, disks and docks, if their maker publishes them. It installs nothing by itself."),
            fine: qsTranslate("HardwareCheck", "firmware updates")
        };
    case "kvm":
        return {
            title: qsTranslate("HardwareCheck", "Load the module for virtual machines"),
            text: qsTranslate("HardwareCheck", "libvirtd is on, but the configuration does not load the KVM module of your processor. Virtual machines are very slow without it."),
            fine: qsTranslate("HardwareCheck", "the KVM module")
        };
    }
}

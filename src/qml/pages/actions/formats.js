.pragma library

function labels() {
    return {
        "iso": qsTranslate("ActionsPage", "Live ISO"),
        "iso-installer": qsTranslate("ActionsPage", "Installer ISO"),
        "qemu": qsTranslate("ActionsPage", "QEMU disk"),
        "qemu-efi": qsTranslate("ActionsPage", "QEMU disk (UEFI)"),
        "raw": qsTranslate("ActionsPage", "Raw disk"),
        "raw-efi": qsTranslate("ActionsPage", "Raw disk (UEFI)"),
        "vmware": qsTranslate("ActionsPage", "VMware"),
        "hyperv": qsTranslate("ActionsPage", "Hyper-V"),
        "kubevirt": qsTranslate("ActionsPage", "KubeVirt VM"),
        "oci": qsTranslate("ActionsPage", "Oracle Cloud"),
        "amazon": qsTranslate("ActionsPage", "Amazon EC2"),
        "azure": qsTranslate("ActionsPage", "Azure"),
        "cloudstack": qsTranslate("ActionsPage", "Apache CloudStack")
    };
}

// What QEMU reads as it is.
function startable(file) {
    return /\.(iso|img|raw|qcow2|vhd|vhdx|vmdk)$/i.test(file);
}

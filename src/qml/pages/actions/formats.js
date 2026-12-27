.pragma library

function labels() {
    return {
        "iso": qsTranslate("ActionsPage", "Live ISO"),
        "iso-installer": qsTranslate("ActionsPage", "Installer ISO"),
        "qemu": qsTranslate("ActionsPage", "QEMU disk"),
        "qemu-efi": qsTranslate("ActionsPage", "QEMU disk (UEFI)"),
        "raw": qsTranslate("ActionsPage", "Raw disk"),
        "raw-efi": qsTranslate("ActionsPage", "Raw disk (UEFI)"),
        "sd-card": qsTranslate("ActionsPage", "SD card"),
        "virtualbox": qsTranslate("ActionsPage", "VirtualBox"),
        "vmware": qsTranslate("ActionsPage", "VMware"),
        "hyperv": qsTranslate("ActionsPage", "Hyper-V"),
        "proxmox": qsTranslate("ActionsPage", "Proxmox VM"),
        "proxmox-lxc": qsTranslate("ActionsPage", "Proxmox container"),
        "lxc": qsTranslate("ActionsPage", "LXC container"),
        "lxc-metadata": qsTranslate("ActionsPage", "LXC container metadata"),
        "kubevirt": qsTranslate("ActionsPage", "KubeVirt VM"),
        "kexec": qsTranslate("ActionsPage", "kexec bundle"),
        "oci": qsTranslate("ActionsPage", "Oracle Cloud"),
        "amazon": qsTranslate("ActionsPage", "Amazon EC2"),
        "azure": qsTranslate("ActionsPage", "Azure"),
        "google-compute": qsTranslate("ActionsPage", "Google Compute Engine"),
        "digital-ocean": qsTranslate("ActionsPage", "DigitalOcean"),
        "linode": qsTranslate("ActionsPage", "Linode"),
        "openstack": qsTranslate("ActionsPage", "OpenStack"),
        "openstack-zfs": qsTranslate("ActionsPage", "OpenStack (ZFS)"),
        "cloudstack": qsTranslate("ActionsPage", "Apache CloudStack"),
        "vagrant-virtualbox": qsTranslate("ActionsPage", "Vagrant (VirtualBox)")
    };
}

function startable(format) {
    return ["iso", "iso-installer", "qemu", "qemu-efi", "raw", "raw-efi"].includes(format);
}

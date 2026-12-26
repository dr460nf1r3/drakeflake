#!/bin/sh
# Writes the `sys`, `proc` and `dev` of a laptop into the folder given as the first argument.
dmi="$1/sys/class/dmi/id"
mkdir -p "$dmi" "$1/proc/self"
echo LENOVO >"$dmi/sys_vendor"
echo 20L5CTO1WW >"$dmi/product_name"
echo 'ThinkPad T480' >"$dmi/product_version"
echo 20L5CTO1WW >"$dmi/board_name"
printf 'vendor_id\t: GenuineIntel\nflags\t\t: fpu vme sse\n' >"$1/proc/cpuinfo"
echo 10 >"$dmi/chassis_type"
printf 'MemTotal:       16294532 kB\n' >"$1/proc/meminfo"

# UEFI with Secure Boot off, a battery and a Bluetooth adapter.
mkdir -p "$1/sys/firmware/efi/efivars" "$1/sys/class/power_supply/BAT0" "$1/sys/class/bluetooth/hci0" "$1/sys/class/ieee80211/phy0" "$1/sys/class/tpm/tpm0"
printf '\006\000\000\000\000' >"$1/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"
echo Battery >"$1/sys/class/power_supply/BAT0/type"
echo 2 >"$1/sys/class/tpm/tpm0/tpm_version_major"

pci() {
	mkdir -p "$1"
	echo "$2" >"$1/class"
	echo "$3" >"$1/vendor"
	echo "$4" >"$1/device"
}
pci "$1/sys/bus/pci/devices/0000:00:02.0" 0x030000 0x8086 0x5917
ln -s ../../../../bus/pci/drivers/i915 "$1/sys/bus/pci/devices/0000:00:02.0/driver"
pci "$1/sys/bus/pci/devices/0000:01:00.0" 0x030200 0x10de 0x1d10
ln -s ../../../../bus/pci/drivers/nouveau "$1/sys/bus/pci/devices/0000:01:00.0/driver"

# The SSD holds the root under another name than the configuration of the fixture says.
mkdir -p "$1/sys/block/nvme0n1/device" "$1/sys/block/nvme0n1/queue" "$1/dev/disk/by-label"
echo 0 >"$1/sys/block/nvme0n1/queue/rotational"
echo 2199023255040 >"$1/sys/block/nvme0n1/queue/discard_max_bytes"
echo 0 >"$1/sys/block/nvme0n1/removable"
ln -s ../../nvme0n1p2 "$1/dev/disk/by-label/root"
printf '25 1 259:2 / / rw,relatime - ext4 /dev/nvme0n1p2 rw\n' >"$1/proc/self/mountinfo"
printf 'Filename\tType\tSize\tUsed\tPriority\n' >"$1/proc/swaps"

# shellcheck shell=sh
# Read-only facts for the checks before a deploy: free space, the paths of the running
# system, what it boots, and which of the paths given as arguments do not exist. The script
# never exits 255, which DrakeFlake reads as "ssh could not reach the node".
exec 2>/dev/null
export LC_ALL=C
section() {
	printf '@@drakeflake %s\n' "$1"
}
section nix
df -P /nix
section boot
df -P /boot
for link in kernel initrd kernel-modules; do
	section "booted-$link"
	readlink "/run/booted-system/$link"
	section "current-$link"
	readlink "/run/current-system/$link"
done
section closure
nix-store -qR /run/current-system
section missing
for path in "$@"; do
	[ -e "$path" ] || printf '%s\n' "$path"
done
section end
exit 0

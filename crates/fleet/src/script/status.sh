# shellcheck shell=sh
# Read-only facts for the Fleet page. Each fact gets its own section, so a missing tool
# leaves only its section empty. The script never exits 255, which DrakeFlake reads as
# "ssh could not reach the node".
exec 2>/dev/null
export LC_ALL=C
section() {
	printf '@@drakeflake %s\n' "$1"
}
section current
readlink /run/current-system
section profile
readlink -f /nix/var/nix/profiles/system
for link in kernel initrd kernel-modules; do
	section "booted-$link"
	readlink "/run/booted-system/$link"
	section "current-$link"
	readlink "/run/current-system/$link"
done
section kernel
uname -r
section uptime
cat /proc/uptime
section state
systemctl is-system-running
section failed
systemctl list-units --failed --plain --no-legend
section version
nixos-version --json
section deployed
stat -c %Y /nix/var/nix/profiles/system
section disk
df -P / /nix
section end
exit 0

# shellcheck shell=sh
# Maintenance of one node. "boot-id" names the current boot, "collect" removes what no
# generation of the last $2 days needs, "restart" names the current boot and restarts the node.
# The script never exits 255, which DrakeFlake reads as "ssh could not reach the node".
case $1 in
boot-id)
	cat /proc/sys/kernel/random/boot_id || exit 1
	;;
collect)
	nix-collect-garbage --delete-older-than "$2d" || exit 1
	;;
restart)
	cat /proc/sys/kernel/random/boot_id || exit 1
	# The delay lets the answer reach DrakeFlake before the connection goes down.
	systemd-run --collect --quiet --no-ask-password --on-active=2 \
		--timer-property=AccuracySec=100ms systemctl reboot || exit 1
	;;
*)
	echo "DrakeFlake: unknown step $1"
	exit 1
	;;
esac
exit 0

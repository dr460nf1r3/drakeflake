# shellcheck shell=sh
# Puts a node back on a system that DrakeFlake recorded before a deploy. $1 is the system,
# $2 the goal (switch, boot or test). Exit 3 means the system is no longer on the node, so
# the exit code 3 of switch-to-configuration becomes 1. The script never exits 255, which
# DrakeFlake reads as "ssh could not reach the node".
system=$1
goal=$2
case $goal in
switch | boot | test) ;;
*)
	echo "DrakeFlake: unknown goal $goal"
	exit 2
	;;
esac
case $system in
/nix/store/*) ;;
*)
	echo "DrakeFlake: $system is not a store path"
	exit 2
	;;
esac
if [ ! -x "$system/bin/switch-to-configuration" ]; then
	echo "DrakeFlake: $system is no longer on this node"
	exit 3
fi
if [ "$goal" != test ]; then
	echo "DrakeFlake: setting the system profile to $system"
	nix-env -p /nix/var/nix/profiles/system --set "$system" || exit 4
fi
echo "DrakeFlake: running switch-to-configuration $goal of $system"
"$system/bin/switch-to-configuration" "$goal"
code=$?
case $code in
3 | 255) exit 1 ;;
*) exit "$code" ;;
esac

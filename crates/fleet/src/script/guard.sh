# shellcheck shell=sh
# The safety timer of a deploy. "start" activates $2 in a unit of its own, which goes back to
# the previous system unless "keep" arrives within $3 seconds after the activation. "await"
# waits for the end of the activation, "back" goes back at once. Whoever makes the folder
# "decided" first decides. The script never exits 255, which DrakeFlake reads as "ssh could
# not reach the node".
dir=/run/drakeflake-guard

fail() {
	echo "DrakeFlake: $1"
	exit 1
}

# Waits for a file with an exit code. A failure prints what the step wrote.
result_of() {
	left=$2
	while [ ! -s "$dir/$1" ]; do
		[ "$left" -gt 0 ] || fail "no answer from the safety timer"
		left=$((left - 1))
		sleep 1
	done
	[ "$(cat "$dir/$1")" = 0 ] && return
	cat "$dir/$1.log"
	exit 1
}

case $1 in
start)
	system=$2
	seconds=$3
	previous=$(readlink -f /run/current-system)
	case $system in
	/nix/store/*) ;;
	*) fail "$system is not a store path" ;;
	esac
	for each in "$system" "$previous"; do
		[ -x "$each/bin/switch-to-configuration" ] || fail "$each is not a system"
	done
	if systemctl is-active --quiet drakeflake-guard.service; then
		fail "another deploy with a safety timer still runs on this node"
	fi
	rm -rf "$dir"
	mkdir -m 700 "$dir" || exit 1
	cat >"$dir/run" <<'RUN'
dir=$1
system=$2
previous=$3
left=$4
"$system/bin/switch-to-configuration" test >"$dir/activated.log" 2>&1
code=$?
[ "$code" = 0 ] || echo "DrakeFlake: the activation ended with exit code $code" >>"$dir/activated.log"
echo 0 >"$dir/activated"
while [ ! -d "$dir/decided" ] && [ ! -e "$dir/back" ] && [ "$left" -gt 0 ]; do
	left=$((left - 1))
	sleep 1
done
if mkdir "$dir/decided" 2>/dev/null; then
	"$previous/bin/switch-to-configuration" test >"$dir/returned.log" 2>&1
	echo "$?" >"$dir/returned"
	exit
fi
{
	nix-env -p /nix/var/nix/profiles/system --set "$system" &&
		"$system/bin/switch-to-configuration" boot
} >"$dir/kept.log" 2>&1
echo "$?" >"$dir/kept"
RUN
	systemd-run --collect --quiet --no-ask-password --service-type=exec \
		--unit=drakeflake-guard --setenv=PATH="$PATH" \
		/bin/sh "$dir/run" "$dir" "$system" "$previous" "$seconds" || exit 1
	echo "DrakeFlake: activating $system with a safety timer"
	;;
await)
	[ -d "$dir" ] || fail "no safety timer runs on this node"
	result_of activated "$3"
	cat "$dir/activated.log"
	;;
keep)
	# A second "keep" comes from an app that lost the answer to its first.
	if mkdir "$dir/decided" 2>/dev/null; then
		: >"$dir/keep"
	elif [ ! -e "$dir/keep" ]; then
		fail "the node already went back to its previous system"
	fi
	result_of kept 120
	echo "DrakeFlake: the new system stays"
	;;
back)
	: >"$dir/back" || exit 1
	result_of returned "$3"
	echo "DrakeFlake: the previous system runs again"
	;;
*)
	fail "unknown step $1"
	;;
esac
exit 0

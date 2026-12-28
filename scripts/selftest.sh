#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
kind=${1:-plain}
run=${2:-$kind}
root=${SELFTEST_ROOT:-${TMPDIR:-/tmp}/drakeflake-selftest}
dir="$root/$run"

case $kind in
plain) fixture=testflake host=testhost ;;
hm) fixture=hmflake host=hmhost ;;
darwin) fixture=darwinflake host=darwinhost ;;
missing) fixture=testflake host=testhost ;;
hive) fixture=hiveflake host=alpha ;;
standalone) fixture=homeflake host=alice@alpha ;;
*)
	echo "usage: $0 [plain|hm|darwin|missing|hive|standalone] [run-name]" >&2
	exit 2
	;;
esac

rm -rf "$dir"
mkdir -p "$dir/shots" "$dir/config" "$dir/cache" "$dir/state"
cp -r "$repo/tests/fixtures/$fixture" "$dir/flake"
chmod -R u+w "$dir/flake"
# The plain suite switches between two flakes.
cp -r "$dir/flake" "$dir/second"

binary=${SELFTEST_BINARY:-$repo/target/${SELFTEST_PROFILE:-debug}/drakeflake}
[ -x "$binary" ] || {
	echo "build first: $binary is missing" >&2
	exit 2
}

export XDG_CONFIG_HOME="$dir/config" XDG_CACHE_HOME="$dir/cache" XDG_STATE_HOME="$dir/state"
# The lock of a real tray would show in the settings, and the socket of a real window would take the requests.
mkdir -m 700 "$dir/runtime"
export XDG_RUNTIME_DIR="$dir/runtime"
export DRAKEFLAKE_FLAKE="$dir/flake" DRAKEFLAKE_HOST="$host"
export QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1

if [ "$kind" = hive ]; then
	# alpha runs the first of these commits, so it is two behind.
	repo_git() {
		local repository=$1
		shift
		git -C "$repository" -c user.name=Test -c user.email=test@example.com -c commit.gpgsign=false "$@"
	}
	hive_git() {
		repo_git "$dir/flake" "$@"
	}
	hive_git init -q
	hive_git add -A
	hive_git commit -qm "alpha: serve the site"
	hive_git rev-parse HEAD >"$dir/shots/alpha-commit"
	hive_git commit -q --allow-empty -m "beta: update the database"
	hive_git commit -q --allow-empty -m "docs: describe the hosts"
	# A folder is the git remote, so the fetch needs no network.
	git clone -q "$dir/flake" "$dir/remote"
	hive_git remote add origin "$dir/remote"
	hive_git fetch -q origin
	hive_git branch -q --set-upstream-to="origin/$(hive_git branch --show-current)"
	echo "gamma is new" >"$dir/remote/notes.txt"
	repo_git "$dir/remote" add notes.txt
	repo_git "$dir/remote" commit -qm "docs: mention gamma"
	repo_git "$dir/remote" commit -q --allow-empty -m "gamma: <b>add</b> notes"
	# A stub that prints recorded colmena output, so no node is ever contacted.
	chmod +x "$dir/flake/stub/colmena" "$dir/flake/stub/terminal" "$dir/flake/stub/nixos-anywhere"
	export DRAKEFLAKE_COLMENA="$dir/flake/stub/colmena"
	# Bootstrap runs a stub that records its arguments. No disk is ever wiped.
	export DRAKEFLAKE_NIXOS_ANYWHERE="$dir/flake/stub/nixos-anywhere"
	# Open terminal records its command here and starts neither a terminal nor ssh.
	export DRAKEFLAKE_TERMINAL="$dir/flake/stub/terminal"
fi
if [ "$kind" = hm ]; then
	# Runs its command without a window, so the sops stub does its work.
	cp "$repo/tests/fixtures/sops/terminal" "$dir/terminal"
	chmod +x "$dir/terminal"
	export DRAKEFLAKE_TERMINAL="$dir/terminal"
fi
if [ "$kind" = missing ]; then
	export DRAKEFLAKE_FLAKE="$dir/no-such-flake"
fi

if [ -n "${SELFTEST_DESKTOP_THEME:-}" ]; then
	if [ "$(uname -s)" = Darwin ]; then
		# The macOS controls are drawn by AppKit, which the offscreen platform lacks.
		# A grabbed image has nothing behind a blurred window, so it stays solid.
		export QT_QPA_PLATFORM=cocoa DRAKEFLAKE_BLUR="${DRAKEFLAKE_BLUR:-off}"
		unset QT_QUICK_BACKEND
	else
		if [ -f "${HOME}/.config/kdeglobals" ]; then
			cp "${HOME}/.config/kdeglobals" "$dir/config/"
		else
			echo "selftest: no ~/.config/kdeglobals, the desktop theme falls back to defaults" >&2
		fi
		integration=$(nix build --no-link --print-out-paths --inputs-from "${SELFTEST_INPUTS_FROM:-$repo}" nixpkgs#kdePackages.plasma-integration)
		export QT_QPA_PLATFORMTHEME=kde QT_PLUGIN_PATH="$integration/lib/qt-6/plugins${QT_PLUGIN_PATH:+:$QT_PLUGIN_PATH}"
	fi

	export DRAKEFLAKE_SELFTEST_THEME=1
fi
if [ -n "${SELFTEST_MAC_ICONS:-}" ]; then
	DRAKEFLAKE_ICON_RCC_DIR=$(nix build --no-link --print-out-paths "${SELFTEST_INPUTS_FROM:-$repo}#icon-resources")
	export DRAKEFLAKE_ICON_RCC_DIR XDG_DATA_DIRS=/nonexistent XDG_CONFIG_DIRS=/nonexistent
	unset XDG_CURRENT_DESKTOP
fi
# The pull request steps get recorded answers, so they neither need GitHub nor use up its request limit.
mkdir -p "$dir/bin"
{
	echo '#!/bin/sh'
	echo "real='$(command -v curl || true)'"
	cat "$repo/tests/fixtures/github/curl"
} >"$dir/bin/curl"
cp "$repo/tests/fixtures/github/gh" "$dir/bin/gh"
# The list of apps has the names of the downloaded files.
mkdir -p "$dir/bin/apps"
gzip -c "$repo/tests/fixtures/catalog/apps.xml" >"$dir/bin/apps/Components-x86_64-linux.xml.gz"
tar -czf "$dir/bin/apps/icons-64x64.tar.gz" -C "$repo/tests/fixtures/catalog/icons" .
{
	echo '#!/bin/sh'
	echo "real='$(command -v git || true)'"
	cat "$repo/tests/fixtures/github/git"
} >"$dir/bin/git"
chmod +x "$dir/bin/git"
# A laptop that nixos-hardware knows, whatever machine runs the test.
sh "$repo/tests/fixtures/hardware/root.sh" "$dir/hardware"
cp -r "$repo/tests/fixtures/hardware/nixos-hardware" "$dir/bin/"
export DRAKEFLAKE_HARDWARE_ROOT="$dir/hardware"
if [ "$kind" = plain ] || [ "$kind" = hm ]; then
	# The impact check compares two recorded systems, whatever this machine runs.
	mkdir -p "$dir/bin/impact"
	cp "$repo"/tests/fixtures/impact/closure-* "$dir/bin/impact/"
	sh "$repo/tests/fixtures/impact/systems.sh" "$dir/bin/impact"
	export DRAKEFLAKE_RUN_ROOT="$dir/bin/impact/run"
fi
if [ "$kind" = plain ]; then
	# A machine that started generation 41 while 42 is the default. The second flake has the save that 42 came from.
	mkdir -p "$dir/rescue/run" "$dir/rescue/proc" "$dir/rescue/nix/var/nix/profiles"
	started=$(readlink "$dir/bin/impact/run/current-system")
	default=$(readlink "$dir/bin/impact/built")
	ln -s "$started" "$dir/rescue/run/booted-system"
	ln -s "$started" "$dir/rescue/run/current-system"
	ln -s "$started" "$dir/rescue/nix/var/nix/profiles/system-41-link"
	ln -s "$default" "$dir/rescue/nix/var/nix/profiles/system-42-link"
	ln -s system-42-link "$dir/rescue/nix/var/nix/profiles/system"
	echo "btime $(($(date +%s) + 60))" >"$dir/rescue/proc/stat"
	export DRAKEFLAKE_RESCUE_ROOT="$dir/rescue"
	second_git() {
		git -C "$dir/second" -c user.name=Test -c user.email=test@example.com "$@"
	}
	second_git init -q
	second_git config commit.gpgsign false
	echo '{ services.printing.enable = false; }' >"$dir/second/rescue.nix"
	second_git add -A
	second_git commit -qm "The flake before the save"
	echo '{ services.printing.enable = true; }' >"$dir/second/rescue.nix"
	second_git commit -qam "DrakeFlake: <b>rescue.nix</b>"
	mkdir -p "$dir/state/drakeflake"
	printf '[{"flake":"%s","host":"%s","commit":"%s","system":"%s","undoes":null}]' \
		"$dir/second" "$host" "$(second_git rev-parse HEAD)" "$default" >"$dir/state/drakeflake/saves.json"
	printf '[{"flake":"%s","host":"%s","running":null,"applied":{},"own":false,"attempt":"none","built":{"system":"%s","newest":42}}]' \
		"$dir/second" "$host" "$(realpath "$dir/bin/impact/built")" >"$dir/state/drakeflake/unapplied.json"
fi
# The Cleanup page gets recorded links and sizes, so its pictures show nothing of this machine.
{
	echo '#!/bin/sh'
	echo "real='$(command -v nix || true)'"
	cat "$repo/tests/fixtures/store/nix"
} >"$dir/bin/nix"
{
	echo '#!/bin/sh'
	echo "real='$(command -v nix-store || true)'"
	echo "links='$dir/links'"
	cat "$repo/tests/fixtures/store/nix-store"
} >"$dir/bin/nix-store"
cp "$repo/tests/fixtures/store/paths.json" "$repo/tests/fixtures/store/profile.json" "$dir/bin/"
sh "$repo/tests/fixtures/store/links.sh" "$dir/links"
# A flake to add and the binary caches, so neither needs the network.
cp "$repo/tests/fixtures/inputs/nix-config.json" "$repo/tests/fixtures/inputs/cachix.json" "$repo/tests/fixtures/inputs/sops-nix.lock" "$dir/bin/"
cp "$repo/tests/fixtures/inputs/metadata.json" "$dir/bin/sops-metadata.json"
# Throwaway projects for the Dev Shells page. Its terminal and direnv only record what they are told.
mkdir -p "$dir/project"
cp -r "$repo/tests/fixtures/devshell/broken" "$dir/broken"
cp "$repo/tests/fixtures/devshell/direnv" "$dir/bin/direnv"
cp "$repo/tests/fixtures/testflake/flake.lock" "$dir/bin/project.lock"
chmod +x "$dir/bin/direnv"
if [ "$kind" = plain ]; then
	cp "$repo/tests/fixtures/hiveflake/stub/terminal" "$dir/bin/terminal"
	chmod +x "$dir/bin/terminal"
	export DRAKEFLAKE_TERMINAL="$dir/bin/terminal"
	{
		echo '#!/bin/sh'
		echo "real='$(command -v nh || true)'"
		cat "$repo/tests/fixtures/store/nh"
	} >"$dir/bin/nh"
	chmod +x "$dir/bin/nh"
fi
cp "$repo/tests/fixtures/vulnix/vulnix" "$dir/bin/vulnix"
# No step reads or changes the services of the real machine.
cp "$repo/tests/fixtures/units/systemctl" "$repo/tests/fixtures/units/journalctl" "$dir/bin/"
chmod +x "$dir/bin/systemctl" "$dir/bin/journalctl"
cp "$repo/tests/fixtures/sops/sops" "$dir/bin/sops"
printf '%s\n' '#!/bin/sh' 'echo "recorded: no KVM" >&2' 'exit 1' >"$dir/bin/qemu-system-$(uname -m)"
chmod +x "$dir/bin/qemu-system-$(uname -m)"
cp "$repo/tests/fixtures/checkup/deadnix" "$repo/tests/fixtures/checkup/statix" "$dir/bin/"
# A new file would make the clean git tree of the hive dirty.
[ "$kind" = hive ] || cp "$repo/tests/fixtures/checkup/leftovers" "$dir/flake/leftovers.nix"
cp "$repo/tests/fixtures/sops/new.yaml" "$dir/bin/sops-new.yaml"
chmod +x "$dir/bin/nix" "$dir/bin/nix-store" "$dir/bin/curl" "$dir/bin/gh" "$dir/bin/vulnix" "$dir/bin/sops" "$dir/bin/deadnix" "$dir/bin/statix"
# The fixtures can come from the store, which is read-only.
chmod -R u+w "$dir"
export PATH="$dir/bin:$PATH"
if [ -n "${SELFTEST_OFFLINE:-}" ]; then
	offline_shim() {
		{
			echo '#!/bin/sh'
			echo "echo \"selftest offline: $1 blocked\" >&2"
			echo 'exit 1'
		} >"$dir/bin/$1"
		chmod +x "$dir/bin/$1"
	}
	offline_shim git
	offline_shim curl
	export DRAKEFLAKE_SELFTEST_OFFLINE=1
fi
if [ -z "${DRAKEFLAKE_FUNCTION_INDEX:-}" ]; then
	"$repo/scripts/function-index.sh" "$dir/functions.json"
	export DRAKEFLAKE_FUNCTION_INDEX="$dir/functions.json"
fi
make_root() {
	local file
	for file in etc/machine-id etc/hosts etc/NetworkManager/system-connections/home.nmconnection \
		var/log/messages var/lib/bluetooth/adapter/info var/cache/app/blob \
		home/alice/Documents/notes.txt home/alice/.cache/app/data home/alice/.config/app/settings.ini; do
		mkdir -p "$1/$(dirname "$file")"
		printf 'selftest %s\n' "$file" >"$1/$file"
	done
	head -c 65536 /dev/zero >"$1/var/cache/app/blob"
}
make_root "$dir/root"
mkdir -p "$dir/blank/etc"
touch "$dir/blank/etc/hosts"
export DRAKEFLAKE_PERSIST_ROOT="$dir/root" DRAKEFLAKE_PERSIST_SNAPSHOT="$dir/blank"
machine=$(uname -n)
export DRAKEFLAKE_SELFTEST_DIR="$dir/shots" DRAKEFLAKE_SELFTEST_APPLY="${SELFTEST_APPLY-save}" DRAKEFLAKE_SELFTEST_SUITE="$kind" DRAKEFLAKE_SELFTEST_MACHINE="$machine"

if [ "$kind" = standalone ]; then
	# The home belongs to alice, so the app runs as her in a folder of its own. No activation reaches a real home.
	sed -i "s|\"/home/|\"$dir/homes/|; s|x86_64-linux|$(uname -m)-linux|" "$dir/flake/flake.nix"
	sh "$repo/tests/fixtures/home/generations.sh" "$dir/homes/alice"
	export USER=alice HOME="$dir/homes/alice"
fi

cd "$repo"
start=$(date +%s)
set +e

if [ -n "${SELFTEST_BINARY:-}" ] || command -v qmllint >/dev/null; then
	# shellcheck disable=SC2086 # the wrapper is a command line
	timeout "${SELFTEST_TIMEOUT:-2400}" ${SELFTEST_WRAPPER:-} "$binary" >"$dir/out.log" 2>&1
else
	# shellcheck disable=SC2086 # the wrapper is a command line
	timeout "${SELFTEST_TIMEOUT:-2400}" nix develop "$repo" -c ${SELFTEST_WRAPPER:-} "$binary" >"$dir/out.log" 2>&1
fi
code=$?
set -e

qml_dir=${DRAKEFLAKE_QML_DIR:-$repo/src/qml}
problems=$(grep -E "\.(qml|js|mjs):[0-9]+(:[0-9]+)?: [A-Za-z]*Error:|^file://$qml_dir/[^ ]+:[0-9]+: |Specified pages do not conform" "$dir/out.log" |
	sort | uniq -c | sort -rn || true)
if [ -n "$problems" ]; then
	echo "SELFTEST FAIL: QML errors in the log" >>"$dir/out.log"
	echo "$problems"
	[ "$code" -ne 0 ] || code=1
fi

elapsed=$(($(date +%s) - start))
printf '%s %s\n' "$code" "$elapsed" >"$dir/result"
grep -E "SELFTEST (PASS|FAIL)" "$dir/out.log" || true
echo "exit=$code elapsed=${elapsed}s log=$dir/out.log shots=$dir/shots"
exit "$code"

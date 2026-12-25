#!/bin/sh
# Adds two small systems to the store and links them below the folder given as the first argument, as `run` and `built`.
folder=$1

rules() {
	mkdir -p "$folder/$1-firewall-start/bin"
	for port in $2; do
		echo "ip46tables -A nixos-fw -p tcp --dport $port -j nixos-fw-accept"
	done >"$folder/$1-firewall-start/bin/firewall-start"
}

system() {
	tree="$folder/nixos-system-testhost-$1"
	units="$tree/etc/systemd/system"
	mkdir -p "$units/multi-user.target.wants"
	printf '[Service]\nExecStart=@%s/%s-firewall-start/bin/firewall-start firewall-start\nX-ReloadIfChanged=true\n' "$folder" "$1" >"$units/firewall.service"
	printf '[Service]\nExecStart=/bin/web %s\n' "$1" >"$units/web.service"
	printf '[Service]\nExecStart=/bin/%s\n' "$2" >"$units/$2.service"
	ln -s "../$2.service" "$units/multi-user.target.wants/$2.service"
	ln -s "/kernel/$1" "$tree/kernel"
	nix-store --add "$tree"
}

mkdir -p "$folder/run"
rules 1 "22 80"
rules 2 "22 443"
ln -s "$(system 1 cups)" "$folder/run/current-system"
ln -s "$folder/run/current-system" "$folder/run/booted-system"
ln -s "$(system 2 printing)" "$folder/built"

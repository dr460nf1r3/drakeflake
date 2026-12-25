#!/bin/sh
# Creates the home of alice with two generations. Only the older one can be activated.
home=$1
store=$home/store
profiles=$home/.local/state/nix/profiles
here=$(dirname "$0")

mkdir -p "$profiles"
for id in 1 2; do
	mkdir -p "$store/$id"
	echo 26.11 >"$store/$id/hm-version"
	ln -s "$store/$id" "$profiles/home-manager-$id-link"
done
cp "$here/activate" "$store/1/activate"
chmod +x "$store/1/activate"
ln -s home-manager-2-link "$profiles/home-manager"
echo "alias ll='ls -l'" >"$home/.bashrc"

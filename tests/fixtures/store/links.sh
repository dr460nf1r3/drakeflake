#!/bin/sh
# Creates the links that nix-store lists in the self-test. The old ones are older than any retention.
links=$1
profiles=$links/home/.local/state/nix/profiles
mkdir -p "$profiles" "$links/site/.direnv" "$links/tools/.direnv"

link() {
	hash=$(printf '%032d' 0 | tr 0 "$1")
	ln -s "/nix/store/$hash-$2" "$3"
}
old() {
	touch -h -t 202501010000 "$1"
}

link 5 user-environment "$profiles/profile-1-link"
old "$profiles/profile-1-link"
link 6 user-environment "$profiles/profile-2-link"
ln -s profile-2-link "$profiles/profile"
link 7 nix-shell-env "$links/site/.direnv/flake-profile-a"
old "$links/site/.direnv/flake-profile-a"
link 8 source "$links/site/.direnv/flake-input"
old "$links/site/.direnv/flake-input"
link 9 nix-shell-env "$links/tools/.direnv/flake-profile-b"
link a site-1.4.0 "$links/site/result"
old "$links/site/result"
link b pre-commit-config.json "$links/tools/.pre-commit-config.yaml"

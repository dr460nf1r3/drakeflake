#!/usr/bin/env bash
# Writes src/qml/pages/recipes/texts and docs/src/recipe-list.md from the recipes in crates/recipes/data.
set -euo pipefail
cd "$(dirname "$0")/.."

texts=src/qml/pages/recipes/texts
mkdir -p "$texts"
rm -f "$texts"/*.js
DRAKEFLAKE_RECORD=1 cargo test --quiet -p drakeflake-recipes --lib -- \
	the_texts_for_translators the_list_in_the_guide

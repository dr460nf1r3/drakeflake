#!/usr/bin/env bash
# Writes src/qml/pages/recipes/texts from the recipes in crates/recipes/data.
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p src/qml/pages/recipes/texts
DRAKEFLAKE_RECORD=1 cargo test --quiet -p drakeflake-recipes the_texts_for_translators

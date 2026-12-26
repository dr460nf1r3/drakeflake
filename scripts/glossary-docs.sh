#!/usr/bin/env bash
# Writes docs/src/glossary.md from the texts in src/qml/main/glossary.js.
set -euo pipefail
cd "$(dirname "$0")/.."

DRAKEFLAKE_RECORD=1 cargo test --quiet -p drakeflake-lint the_guide_page

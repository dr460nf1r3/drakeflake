#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

DRAKEFLAKE_RECORD=1 cargo test --quiet -p drakeflake-app recorded

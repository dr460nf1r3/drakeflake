#!/usr/bin/env bash
# Evaluates the configurations that the recipes make with each of their answers. Nothing is built.
# Takes the ids of recipes, or checks all of them.
set -euo pipefail
cd "$(dirname "$0")/.."

DRAKEFLAKE_RECIPES="$*" cargo test -p drakeflake-recipes --lib every_answer_makes_a_system -- \
	--ignored --nocapture

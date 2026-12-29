#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../docs/site"

pnpm install --frozen-lockfile
pnpm build

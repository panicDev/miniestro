#!/bin/bash
# Sets up a web benchmark job (web-bench.yml) on any of GitHub's runners (bash; Git Bash on
# Windows): Maestro 2.12.1 from its release zip, and Tester Army's web benchmark app, built and
# served on port 4280. The tools set up are those of BENCH_TOOLS (comma-separated); all when it
# is empty.
set -euo pipefail
repo="$(cd "$(dirname "$0")/../.." && pwd)"
tools="$repo/bench/tools"
wanted() { [ -z "${BENCH_TOOLS:-}" ] || [[ ",${BENCH_TOOLS// /}," == *",$1,"* ]]; }
get() { curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors "$@"; }

pids=()
# A Firefox field (MINIESTRO_BENCH_WEB_BROWSER=firefox, bench/web/FIREFOX.md): no Maestro (its web
# mode drives Chrome only). The Firefox miniestro drives is the workflow's (MINIESTRO_FIREFOX).
firefox=""; [ "${MINIESTRO_BENCH_WEB_BROWSER:-chrome}" = firefox ] && firefox=1
if [ -z "$firefox" ] && wanted maestro && [ ! -d "$tools/maestro-2.12.1" ]; then
  (
    get -o "${RUNNER_TEMP:-/tmp}/maestro.zip" https://github.com/mobile-dev-inc/maestro/releases/download/cli-2.12.1/maestro.zip
    mkdir -p "$tools/maestro-2.12.1"
    unzip -q -o "${RUNNER_TEMP:-/tmp}/maestro.zip" -d "$tools/maestro-2.12.1"
  ) &
  pids+=("$!")
fi
bash "$repo/bench/web/build-app.sh"
# Expanded only when set: macOS's bash 3.2 calls an empty array unbound under `set -u` (a run of
# miniestro alone starts no setup).
for p in ${pids[@]+"${pids[@]}"}; do wait "$p"; done
bash "$repo/bench/web/serve-app.sh"

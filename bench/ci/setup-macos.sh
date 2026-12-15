#!/bin/bash
# The competitors on a macOS runner for the iOS benchmark, at the versions the benchmark pins,
# with what each needs in the environment ($GITHUB_ENV). Run from the repository. Only the
# tools in $BENCH_TOOLS (comma-separated; all when unset) are set up.
set -euo pipefail
tools="$PWD/bench/tools"
mkdir -p "$tools"
env_out="${GITHUB_ENV:-/dev/stdout}"
wanted() { [ -z "${BENCH_TOOLS:-}" ] || [[ ",$BENCH_TOOLS," == *",$1,"* ]]; }
# The two release downloads are kept in the workflow's cache (bench/tools): GitHub's release
# downloads time out on and off, and a job then needs none of them.
get() { curl -fsSL --retry 10 --retry-delay 15 --retry-all-errors "$@"; }

# Maestro 2.12.1 (it drives iOS simulators through its own XCTest runner).
if wanted maestro && [ ! -d "$tools/maestro-2.12.1" ]; then
  get -o "$RUNNER_TEMP/maestro.zip" https://github.com/mobile-dev-inc/maestro/releases/download/cli-2.12.1/maestro.zip
  mkdir -p "$tools/maestro-2.12.1"
  unzip -q -o "$RUNNER_TEMP/maestro.zip" -d "$tools/maestro-2.12.1"
fi

# speedrun 0.2.11 for Apple Silicon.
if wanted speedrun; then
  if [ ! -d "$tools/speedrun" ]; then
    mkdir -p "$tools/speedrun"
    get https://github.com/hubastard/speedrun/releases/download/v0.2.11/speedrun-v0.2.11-macos-arm64.tar.gz | tar xz -C "$tools/speedrun"
  fi
  sr=$(find "$tools/speedrun" -type f -name speedrun | head -1)
  chmod +x "$sr"
  echo "SPEEDRUN_BIN=$sr" >> "$env_out"
  echo "speedrun: $sr"
fi

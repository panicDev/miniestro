#!/bin/bash
# The competitors on a Linux runner, at the versions the benchmark pins, with what each needs
# in the environment ($GITHUB_ENV). Run from the repository. Only the tools in $BENCH_TOOLS
# (comma-separated; all when unset) are set up, each alongside the others: independent
# downloads and installs, one after another they left the runner idle.
set -euo pipefail
tools="$PWD/bench/tools"
mkdir -p "$tools"
env_out="${GITHUB_ENV:-/dev/stdout}"
wanted() { [ -z "${BENCH_TOOLS:-}" ] || [[ ",${BENCH_TOOLS// /}," == *",$1,"* ]]; }
# The two release downloads are kept in the workflow's cache (bench/tools): GitHub's release
# downloads time out on and off, and a job then needs none of them.
get() { curl -fsSL --retry 10 --retry-delay 15 --retry-all-errors "$@"; }
# Maestro 2.12.1: its release zip (bench/tools/maestro-2.12.1/maestro, as the harness expects).
install_maestro() {
  [ -d "$tools/maestro-2.12.1" ] && return
  get -o "$RUNNER_TEMP/maestro.zip" https://github.com/mobile-dev-inc/maestro/releases/download/cli-2.12.1/maestro.zip
  mkdir -p "$tools/maestro-2.12.1"
  unzip -q -o "$RUNNER_TEMP/maestro.zip" -d "$tools/maestro-2.12.1"
}

# speedrun 0.2.11.
install_speedrun() {
  [ -d "$tools/speedrun" ] && return
  mkdir -p "$tools/speedrun"
  get https://github.com/hubastard/speedrun/releases/download/v0.2.11/speedrun-v0.2.11-linux-x86_64.tar.gz | tar xz -C "$tools/speedrun"
}

# Each wanted tool in the background; any one failing fails the setup.
pids=()
if wanted maestro; then install_maestro & pids+=("$!"); fi
if wanted speedrun; then install_speedrun & pids+=("$!"); fi
for pid in "${pids[@]}"; do wait "$pid"; done

if wanted speedrun; then
  sr=$(find "$tools/speedrun" -type f -name speedrun | head -1)
  chmod +x "$sr"
  echo "SPEEDRUN_BIN=$sr" >> "$env_out"
  echo "speedrun: $sr"
fi

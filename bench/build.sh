#!/bin/sh
# Builds the two miniestro binaries the benchmark compares, embedding one agent jar:
#   target/release/miniestro.exe   native Windows build (builds the agent from agent/android)
#   /opt/bench/miniestro           Linux build in the WSL distribution: static musl
# Two builds with different agents on one device delete each other's jar and push their own on
# every run, so the Linux build takes the jar the Windows build just made. The Linux binary is
# then checked against its size budget (crates/miniestro/tests/size.rs).
#
# Needs musl-tools and lld in the distribution. Run from the repository root in Git Bash:
#   sh bench/build.sh
set -e
distro=${MINIESTRO_BENCH_WSL:-MiniestroUbuntu}

cargo build --release -p miniestro
jar=$(ls -t target/release/build/miniestro-*/out/miniestro-agent.jar | head -n 1)
cp "$jar" bench/tools/miniestro-agent.jar

# Linux: the static musl release, built as the bench workflows build it (bench/ci/build-linux.sh,
# read without the CRLF a Windows checkout gives it).
repo=$(wsl -d "$distro" -u root -- wslpath -a "$(pwd -W)" | tr -d '\r')
MSYS_NO_PATHCONV=1 wsl -d "$distro" -u root -- sh -c "
  set -e
  . /root/.cargo/env
  cd '$repo'
  export MINIESTRO_AGENT_JAR='$repo/bench/tools/miniestro-agent.jar'
  tr -d '\r' < bench/ci/build-linux.sh | CARGO_TARGET_DIR=/root/miniestro-target sh -s /opt/bench/miniestro
  CARGO_TARGET_DIR=/root/miniestro-target-test MINIESTRO_SIZE_BIN=/opt/bench/miniestro \
    cargo test -q --release -p miniestro --test size --target x86_64-unknown-linux-musl
"
target/release/miniestro.exe --version
MSYS_NO_PATHCONV=1 wsl -d "$distro" -u root -- /opt/bench/miniestro --version

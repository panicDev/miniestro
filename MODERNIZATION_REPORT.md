# Modernization Report — miniestro

**Audited:** 2026-12-16 · **Commit:** `e32d219` · **Branch:** `main`
**Stack:** Rust 1.100 workspace (`miniestro` CLI/MCP, `miniestro-bench`, `miniestro-hotpaths`), Java Android agent, Swift iOS agent, embedded JavaScript, GitHub Actions
**Size:** 165 source files, ~77.3 kLOC (70,239 Rust lines)
**Baseline:** AMBER — builds and 1445 tests pass (2 ignored), but `cargo fmt --all --check` fails and the latest `ci`, `ios` and `web` runs on `main` are red.

## Summary

| Severity | Count |
|---|---:|
| Critical | 0 |
| High | 9 |
| Medium | 57 |
| Low | 31 |

`miniestro` is a dense, tested Rust workspace with two native agents and an unusually thorough benchmark harness; its main risks are false-green or fragile gates rather than a broken build. The highest-impact defects are a shard-splitting edge case that reports success with zero tests, CI workflows that fail on formatting, a Rust toolchain pin below the workspace MSRV and a stale Xcode project, a protocol parser that crashes the Android agent before authentication, and unverified third-party downloads executed by bench setup scripts. Dependency currency is dominated by two deprecated/high-blast hardening projects (`rquickjs` and `serde_yaml`) plus older major pins of four GitHub Actions. The plan stabilizes CI and the test baseline first, hardens protocol/security boundaries and the patch/minor wave next, then modernizes majors, cleans and covers the codebase, and finishes with UX, performance and documentation alignment.

**Top 5 by impact:** `F-BUG-001` — shard split can pass with 0 flows and exit 0; `F-CI-001` — formatting failure blocks clippy on every main run; `F-CI-002` — iOS CI pins rustc 1.99.1 against workspace MSRV 1.100; `F-SEC-001` — CI/bench setup executes unverified downloads; `F-DEP-004` — `serde_yaml` is deprecated and keeps the RUSTSEC-2024-0449 ignore alive.

## Baseline

| Row | Value | Evidence |
|---|---|---|
| Build | pass (27s) | `cargo build --locked` → exit 0 |
| Tests runnable | yes | `cargo test --locked --workspace` → exit 0 |
| Test pass rate | 1445 passed / 0 failed / 2 ignored | `cargo test --locked --workspace` → 53 test summaries, 1445 passed, 0 failed, 2 ignored (`agent_memory`, `hide_keyboard_puts_away_a_keyboard_only_a_drag_closes`) |
| Coverage | 89.53% lines (CI full suite, floor 89.0, target 95) / 83.93% lines local workspace-only (functions 83.30%, regions 80.58%) | CI run `49652525844`: `Line coverage: 89.52618453865338% (floor 89.0%, target 95%)`; `cargo +stable llvm-cov --workspace` → TOTAL 25,263 lines, 4,061 missed, 83.93% |
| Lint / typecheck | clippy 0 errors, 0 warnings; fmt fails on 16 files | `cargo clippy --locked --workspace --all-targets -- -D warnings` → exit 0; `cargo fmt --all --check` → exit 1 on 16 files (15 hunks in `crates/miniestro-bench/tests/schedule.rs` plus diffs in 15 other files) |
| CI | 12 workflows; latest `main` runs: `ci` failed (fmt), `ios` failed (rustc 1.99.1 unsupported + stale Xcode project), `web` failed (3 macOS/safari jobs cancelled), `coverage` success 89.526% | `.github/workflows/*.yml`; `gh run view` for runs 49652525827, 49652525980, 49652525898, 49652525844 |
| Runtime declared vs installed | Rust 1.100 declared / stable 1.100.1 installed (active nightly 1.100.0); iOS workflow separately pins `1.99.1` | `Cargo.toml:15`; `rustc --version`; `.github/workflows/ios.yml:52` |
| Lockfile | present and tracked (`Cargo.lock`, 87 packages; all `--locked` probes passed) | `Cargo.lock`; `git ls-files Cargo.lock` |
| Last commit | 2026-12-16, 2 commits in 12 months (squashed "Initial Upload"), no git tags or GitHub releases | `git log -1 --format=%cd`; `git log --since=12.months --oneline`; `git ls-remote --tags miniestro`; `gh release list` |

**Verdict:** AMBER
**Test command of record:** `cargo test --locked --workspace` — every P0–P4 plan task's acceptance criteria reference this. Pre ACs do not. The recorded bar is ≥ 1445 passed, 0 failed, ≤ 2 ignored.

## Dimension coverage

| Dim | Disposition | Path | Findings |
|---|---|---|---:|
| DEP | Audited | own probes (Rust/Cargo lockfile, workspace manifests, GitHub Actions pins; no other ecosystems detected) | 27 |
| BUG | Audited | inline (installed `code-review` skill has no `mode:review`; reduced depth) | 8 |
| PERF | Audited | inline (installed `code-review` skill has no `mode:perf`; reduced depth) | 9 |
| UX | Audited | inline static source review of the HTML report (no browser or assistive-technology run) | 2 |
| CLEAN | Audited | inline | 15 |
| DEAD | Audited | inline | 3 |
| TEST | Audited | inline | 8 |
| CI | Audited | inline | 10 |
| SEC | Audited | inline | 4 |
| DOCS | Audited | inline | 11 |

## Dependency currency

| ID | Package | Ecosystem | Installed | Latest | Gap | Risk | Blast | Wave | Severity | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| F-DEP-001 | rquickjs | Rust (Cargo) | 0.9.0 | 0.15.0 | major×6 (0.x minors) | none | 4 source files; core JS runtime for every flow script | W4 | High | `crates/miniestro/Cargo.toml:26` |
| F-DEP-004 | serde_yaml | Rust (Cargo) | 0.9.34+deprecated | 0.9.34+deprecated | none — deprecated, replacement required | deprecated | 3 source files (flow parser, workspace loader); all YAML flow parsing | W4 | High | `crates/miniestro/Cargo.toml:25` |
| F-DEP-002 | rquickjs-core | Rust (Cargo) | 0.9.0 | 0.15.0 | major×6 | none | transitive via rquickjs | W4 | Medium | `Cargo.lock:532` |
| F-DEP-003 | rquickjs-sys | Rust (Cargo) | 0.9.0 | 0.15.0 | major×6 | none | transitive via rquickjs-core; C build with cc | W4 | Medium | `Cargo.lock:541` |
| F-DEP-005 | unsafe-libyaml | Rust (Cargo) | 0.2.11 | 0.2.11 | none — unmaintained (RUSTSEC-2024-0449) | unmaintained | transitive via serde_yaml | W4 | Medium | `Cargo.lock:728` |
| F-DEP-006 | windows-sys | Rust (Cargo) | 0.61.2 | 0.101.0 | major (0.x minor) | none | 4 source files, Windows-only cfgs | W4 | Medium | `crates/miniestro/Cargo.toml:43` |
| F-DEP-007 | windows-link | Rust (Cargo) | 0.2.1 | 0.101.0 | major (0.x minor) | none | transitive via windows-sys | W4 | Medium | `Cargo.lock:734` |
| F-DEP-008 | condtype | Rust (Cargo, dev) | 1.3.0 | 1.3.0 | none | unmaintained (no release since 2023-08-20) | transitive dev-only via codspeed-divan-compat-walltime | Deferred | Medium | `Cargo.lock:191` |
| F-DEP-009 | num-traits | Rust (Cargo, dev) | 0.2.19 | 0.2.19 | none | unmaintained heuristic (no release since 2024-05-03) | transitive dev-only via statrs/approx/codspeed | Deferred | Medium | `Cargo.lock:427` |
| F-DEP-010 | fdeflate | Rust (Cargo, dev) | 0.3.7 | 0.3.7 | none | unmaintained heuristic (no release since 2024-12-06) | transitive dev-only via png | Deferred | Medium | `Cargo.lock:256` |
| F-DEP-011 | approx | Rust (Cargo) | 0.5.1 | 0.7.0 | major | none | transitive dev via statrs/codspeed | Deferred | Medium | `Cargo.lock:33` |
| F-DEP-012 | bit-set | Rust (Cargo) | 0.8.0 | 0.11.1 | major | none | transitive via fancy-regex | Deferred | Medium | `Cargo.lock:48` |
| F-DEP-013 | bit-vec | Rust (Cargo) | 0.8.0 | 0.10.2 | major | none | transitive via bit-set | Deferred | Medium | `Cargo.lock:57` |
| F-DEP-014 | itertools | Rust (Cargo) | 0.14.0 | 0.16.0 | major | none | transitive dev proc-macro via codspeed-divan-compat-macros | Deferred | Medium | `Cargo.lock:315` |
| F-DEP-015 | statrs | Rust (Cargo) | 0.18.0 | 0.19.1 | major | none | transitive dev via codspeed | Deferred | Medium | `Cargo.lock:637` |
| F-DEP-024 | actions/checkout | GitHub Actions | v4 (4 uses) | v7.0.1 | major×3 | stale major | 4 workflow uses (`ci.yml:29,54,71`; `web.yml:144`) | W4 | Medium | `.github/workflows/ci.yml:29` |
| F-DEP-025 | actions/setup-java | GitHub Actions | v4 (7 uses) | v6.3.0 | major×2 | stale major | 7 workflow uses across Android/bench workflows | W4 | Medium | `.github/workflows/android-bench.yml:79` |
| F-DEP-026 | actions/setup-node | GitHub Actions | v4 (2 uses) | v7.2.0 | major×3 | stale major | 2 workflow uses (`web-bench.yml`, `web-android-bench.yml`) | W4 | Medium | `.github/workflows/web-bench.yml:106` |
| F-DEP-027 | browser-actions/setup-chrome | GitHub Actions | v1 (1 use) | v2.2.0 | major×1 | stale major | 1 workflow use (`web-bench.yml`) | W4 | Medium | `.github/workflows/web-bench.yml:115` |
| F-DEP-016 | autocfg | Rust (Cargo) | 1.5.1 | 1.5.2 | patch | none | transitive build dependency | W2 | Low | `Cargo.lock:42` |
| F-DEP-017 | cc | Rust (Cargo) | 1.13.0 | 1.14.0 | minor | none | transitive build dependency via rquickjs-sys/codspeed | W2 | Low | `Cargo.lock:75` |
| F-DEP-018 | divan-macros | Rust (Cargo, dev) | 0.1.17 | 0.1.21 | patch | none | transitive dev proc-macro via codspeed-divan-compat | W2 | Low | `Cargo.lock:206` |
| F-DEP-019 | find-msvc-tools | Rust (Cargo) | 0.1.17 | 0.1.18 | patch | none | transitive build dependency via cc | W2 | Low | `Cargo.lock:265` |
| F-DEP-020 | indexmap | Rust (Cargo) | 2.14.2 | 2.15.0 | minor | none | transitive via serde_yaml/toml_edit | W2 | Low | `Cargo.lock:305` |
| F-DEP-021 | zlib-rs | Rust (Cargo) | 0.6.9 | 0.6.10 | patch | none | transitive compression dependency | W2 | Low | `Cargo.lock:758` |
| F-DEP-022 | miniz_oxide (duplicate) | Rust (Cargo) | 0.8.9 + 0.9.1 | 0.9.1 | duplicate | none | transitive duplicate; no direct imports | Deferred | Low | `Cargo.lock:395` |
| F-DEP-023 | syn (duplicate) | Rust (Cargo, build/dev) | 2.0.119 + 3.0.10 | 3.0.10 | duplicate (2 majors) | none | transitive proc-macro duplicate across dependencies | Deferred | Low | `Cargo.lock:647` |

**Runtime and toolchain**

| Component | Declared | Installed | Current stable | Status | Severity |
|---|---|---|---|---|---|
| Rust workspace toolchain | `rust-version = "1.100"` (`Cargo.toml:15`) | stable 1.100.1 (active nightly 1.100.0) | 1.100.1 | current | — |
| iOS workflow Rust pin | `RUST_TOOLCHAIN: "1.99.1"` (`.github/workflows/ios.yml:52`, `ios-bench.yml:32`) | not installed matching 1.99.1 on CI | 1.100.1 | inconsistent with workspace MSRV | — (see F-CI-002) |
| JDK / Android SDK (build prerequisites) | JDK 17+; `ANDROID_HOME` or `ANDROID_SDK_ROOT` (`crates/miniestro/build.rs:3`) | not separately probed; `cargo build --locked` succeeded including agent jar | — | build prerequisites satisfied at audit | — |

**Upgrade waves**

| Wave | Contents | Lands in |
|---|---|---|
| W0 | Lockfile committed and baseline tooling (`--locked` probes, coverage/lint commands) | P0 |
| W1 | No fixed-release security bump available; `unsafe-libyaml` RUSTSEC-2024-0449 has no fixed release and is removed with the `serde_yaml` replacement in W4 | P1 gate (Task 2.5); removal lands in P2 Task 3.6 |
| W2 | Patch/minor batch — 6 packages (`autocfg`, `cc`, `divan-macros`, `find-msvc-tools`, `indexmap`, `zlib-rs`) | P1 Task 2.4 |
| W3 | Runtime/toolchain — no Rust upgrade required (1.100 declared/current); iOS workflow pin mismatch fixed in P0 Task 0.2 | No W3 task (fixed in P0 Task 0.2) |
| W4 | 7 major families — 4 GitHub Actions (`checkout`, `setup-java`, `setup-node`, `setup-chrome`), `windows-sys`/`windows-link`, `serde_yaml` replacement/`unsafe-libyaml` removal, `rquickjs`/`rquickjs-core`/`rquickjs-sys` | P2 Tasks 3.1–3.7 |
| Deferred | 10 upstream-pinned transitive findings (F-DEP-008..015, F-DEP-022, F-DEP-023) | Deferred section of plan |

## Findings

### DEP

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-DEP-001 | High | `crates/miniestro/Cargo.toml:26` | `rquickjs` 0.9.0 is six breaking minor revisions behind 0.15.0 and hosts every flow's JavaScript runtime. | Upgrade `rquickjs` to 0.15.0 via a migration spike covering the JS runtime and script API. | M | |
| F-DEP-004 | High | `crates/miniestro/Cargo.toml:25` | `serde_yaml` is pinned to the deprecated `0.9.34+deprecated` release and pulls unmaintained `unsafe-libyaml`. | Replace `serde_yaml` with a maintained YAML parser (`serde_yaml_ng` or `serde_norway`) after a compatibility spike. | M | |
| F-DEP-002 | Medium | `Cargo.lock:532` | `rquickjs-core` 0.9.0 trails the 0.15.0 release that `rquickjs` must migrate to. | Bump `rquickjs-core` alongside `rquickjs` in the same major-upgrade task. | S | |
| F-DEP-003 | Medium | `Cargo.lock:541` | `rquickjs-sys` 0.9.0 trails 0.15.0 and is rebuilt from C sources during migration. | Bump `rquickjs-sys` alongside `rquickjs` and verify the QuickJS C build on all targets. | S | |
| F-DEP-005 | Medium | `Cargo.lock:728` | `unsafe-libyaml` 0.2.11 is unmaintained and triggers RUSTSEC-2024-0449, currently ignored in CI. | Remove `unsafe-libyaml` transitively by replacing `serde_yaml` and delete the RUSTSEC ignore. | S | |
| F-DEP-006 | Medium | `crates/miniestro/Cargo.toml:43` | `windows-sys` 0.61.2 is a major 0.x revision behind 0.101.0 across Windows-only code. | Upgrade `windows-sys` to 0.101.0 after a Windows API migration spike. | M | |
| F-DEP-007 | Medium | `Cargo.lock:734` | `windows-link` 0.2.1 trails 0.101.0 and is pulled by `windows-sys`. | Update `windows-link` with `windows-sys` in the same major-upgrade task. | S | |
| F-DEP-008 | Medium | `Cargo.lock:191` | Dev-only transitive `condtype` 1.3.0 has had no release since 2023-08-20. | Track upstream CodSpeed/divan release that drops or replaces `condtype`. | S | |
| F-DEP-009 | Medium | `Cargo.lock:427` | Dev-only transitive `num-traits` 0.2.19 has had no release since 2024-05-03. | Re-evaluate when statrs/approx/CodSpeed update their dependency ranges. | S | |
| F-DEP-010 | Medium | `Cargo.lock:256` | Dev-only transitive `fdeflate` 0.3.7 has had no release since 2024-12-06. | Re-evaluate when `png` 0.18.x changes its deflate dependency. | S | |
| F-DEP-011 | Medium | `Cargo.lock:33` | Transitive `approx` 0.5.1 trails 0.7.0, pinned by statrs/codspeed. | Upgrade parent statrs/CodSpeed or replace the dev benchmark dependency when compatible. | S | |
| F-DEP-012 | Medium | `Cargo.lock:48` | Transitive `bit-set` 0.8.0 trails 0.11.1, pinned by `fancy-regex` 0.21. | Upgrade `fancy-regex` when it allows a newer `bit-set`. | S | |
| F-DEP-013 | Medium | `Cargo.lock:57` | Transitive `bit-vec` 0.8.0 trails 0.10.2, pinned by `bit-set`. | Update `bit-vec` together with `bit-set` once the parent allows it. | S | |
| F-DEP-014 | Medium | `Cargo.lock:315` | Dev-only transitive `itertools` 0.14.0 trails 0.16.0, pinned by CodSpeed proc macros. | Update with the next `codspeed-divan-compat-macros` release. | S | |
| F-DEP-015 | Medium | `Cargo.lock:637` | Dev-only transitive `statrs` 0.18.0 trails 0.19.1, pinned by `codspeed` 6.1. | Update with the next compatible `codspeed`/divan release. | S | |
| F-DEP-024 | Medium | `.github/workflows/ci.yml:29` | `actions/checkout` remains v4 in four workflow jobs while v7 is used elsewhere (latest v7.0.1). | Update the four v4 pins to v7.0.1 after checking v5–v7 breaking changes. | S | |
| F-DEP-025 | Medium | `.github/workflows/android-bench.yml:79` | `actions/setup-java` is on v4 across seven uses while latest v6.3.0 exists. | Update all seven pins to v6.3.0 after checking v5–v6 breaking changes. | S | |
| F-DEP-026 | Medium | `.github/workflows/web-bench.yml:106` | `actions/setup-node` is on v4 in two uses while latest v7.2.0 exists. | Update both pins to v7.2.0 after checking v5–v7 breaking changes. | S | |
| F-DEP-027 | Medium | `.github/workflows/web-bench.yml:115` | `browser-actions/setup-chrome` is on v1 while latest v2.2.0 exists. | Update the pin to v2.2.0 after checking v2 breaking changes. | S | |
| F-DEP-016 | Low | `Cargo.lock:42` | Transitive `autocfg` 1.5.1 has a patch update to 1.5.2. | Refresh in the Rust patch/minor batch with `cargo update`. | S | |
| F-DEP-017 | Low | `Cargo.lock:75` | Transitive `cc` 1.13.0 has a minor update to 1.14.0. | Refresh in the Rust patch/minor batch with `cargo update`. | S | |
| F-DEP-018 | Low | `Cargo.lock:206` | Transitive dev `divan-macros` 0.1.17 has an update to 0.1.21. | Refresh in the Rust patch/minor batch with `cargo update`. | S | |
| F-DEP-019 | Low | `Cargo.lock:265` | Transitive build tool `find-msvc-tools` 0.1.17 has a patch update to 0.1.18. | Refresh in the Rust patch/minor batch with `cargo update`. | S | |
| F-DEP-020 | Low | `Cargo.lock:305` | Transitive `indexmap` 2.14.2 has a minor update to 2.15.0. | Refresh in the Rust patch/minor batch with `cargo update`. | S | |
| F-DEP-021 | Low | `Cargo.lock:758` | Transitive `zlib-rs` 0.6.9 has a patch update to 0.6.10. | Refresh in the Rust patch/minor batch with `cargo update`. | S | |
| F-DEP-022 | Low | `Cargo.lock:395` | `miniz_oxide` is locked at both 0.8.9 and 0.9.1 because separate parents pin different 0.x ranges. | Consolidate via parent updates when available; monitor duplicate with `cargo tree -d`. | S | |
| F-DEP-023 | Low | `Cargo.lock:647` | `syn` is locked at both 2.0.119 and 3.0.10 across proc-macro dependencies. | Consolidate when proc-macro dependencies update to `syn` 3. | S | |

### BUG

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-BUG-001 | High | `crates/miniestro/src/main.rs:983` | `--shard-split N` truncates device serials with `.take(shards)` even when shard index exceeds available devices, so a shard can run zero flows and exit 0 as a false green. | Reject out-of-range shard indices or return a non-green result when a shard selects no device/flows; add a regression test. | M | |
| F-BUG-002 | High | `agent/android/src/dev/miniestro/agent/Channel.java:85` | The Android agent parses the first frame with `Codec.parse(readFrame(in))` before checking the token, and a malformed frame throws into `Start.java` which exits the agent. | Authenticate/bound the hello frame before parsing and handle malformed frames per connection without killing the agent. | M | |
| F-BUG-003 | Medium | `crates/miniestro/src/ios.rs:1061` | The iOS host writes its state file with default permissions, uses a 64-bit token path, and embeds a token prefix in the log filename. | Write state with 0600, use a 128-bit token, and remove token material from filenames. | M | |
| F-BUG-004 | Medium | `agent/ios/Agent/Bridge.swift:204` | The iOS bridge allocates `Data(count: n)` from an unauthenticated length field before token verification and defaults the token to an empty string when `MINIESTRO_TOKEN` is absent. | Verify token/configured token before reading, cap frame length, and fail closed when the token is empty or missing. | M | |
| F-BUG-005 | Medium | `crates/miniestro/src/adb_wire.rs:211` | `adb_wire` allocates `vec![0u8; len]` from a packet-supplied length without an upper bound; Android `Shell.java` similarly buffers unbounded shell output. | Enforce a maximum frame/output size on both host and agent paths and return an error instead of allocating. | M | |
| F-BUG-006 | Medium | `crates/miniestro/src/runner.rs:2508` | `runShell` timeout kills only the direct child, leaves descendants and threads running, and captures output without a bound. | Kill the whole process tree on timeout, bound captured output, and join reader threads. | M | |
| F-BUG-007 | Medium | `crates/miniestro/src/runner.rs:930` | `output_file` joins a flow-supplied name directly onto the output directory, allowing `..` path traversal outside the debug output folder. | Sanitize/confine the output path to the debug output directory and reject traversal components. | S | |
| F-BUG-008 | Medium | `crates/miniestro/src/android_device.rs:117` | `AndroidDevice` and `IosDevice` `Drop` implementations do not stop an active recording, leaving simulator/device recording processes running after failure or early exit. | Stop active recordings in `Drop` for both backends and add tests for cleanup on drop. | M | |

### PERF

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-PERF-001 | Medium | `agent/android/src/dev/miniestro/agent/Tree.java:173` | Each node resolves hint/error strings on every tree serialization even when absent, producing per-node allocations in the hot screen-read path. | Resolve nullable text fields lazily or reuse cached strings and avoid per-node empty-string work. | M | |
| F-PERF-002 | Medium | `agent/android/src/dev/miniestro/agent/Tree.java:109` | `mix` calls `getBytes` per string while mixing accessibility-tree fields, allocating repeatedly during screen reads. | Hash/encode strings without per-field byte-array allocations. | S | |
| F-PERF-003 | Medium | `agent/android/src/dev/miniestro/agent/Idle.java:206` | Every idle poll recomputes `screen.signature()` and rebuilds maps/sets in lines 262–277 instead of reusing the parsed tree state. | Cache the signature and map/set structures once per screen update and reuse them in the poll loop. | M | |
| F-PERF-004 | Medium | `agent/android/src/dev/miniestro/agent/Channel.java:223` | `tapIf` computes a full screen JSON dump to check for a change and then discards the parsed JSON at line 228. | Reuse the parsed tree/fingerprint directly instead of serializing and re-parsing JSON. | S | |
| F-PERF-005 | Medium | `crates/miniestro/src/select.rs:71` | The selector cache clears the entire cache when it grows beyond 512 entries, causing repeated recomputation under varied selector workloads. | Evict only old entries or use a bounded LRU/clock eviction instead of clearing all entries. | S | |
| F-PERF-006 | Low | `crates/miniestro/src/web.rs:865` | Iframe handling clones and splices node arrays across every event update rather than updating in place. | Reuse buffers and update in place for iframe node maintenance. | S | |
| F-PERF-007 | Low | `crates/miniestro/src/runner.rs:2514` | `run_shell` polls process completion with a 2 ms sleep loop, adding wakeups and latency. | Poll with backoff or use a blocking wait with timeout handling. | S | |
| F-PERF-008 | Low | `crates/miniestro/src/android_device.rs:676` | `call_now` clones the request on every retry path even when no retry is needed. | Clone lazily only after a detected failure/retry. | S | |
| F-PERF-009 | Low | `crates/miniestro/src/runner.rs:2054` | `wheel_step` builds a `HashSet<String>` by cloning every row string on each call. | Borrow string slices (`HashSet<&str>`) or reuse the set across steps. | S | |

### UX

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-UX-001 | Medium | `crates/miniestro/src/report.rs:475` | Flow and step status glyphs (`report.rs:475`, `:494`) are `aria-hidden="true"` and status is conveyed only by colour/mark, so screen-reader users cannot determine pass/fail state. | Add visible/accessible textual status labels and expose per-flow/per-step state to assistive technology. | M | |
| F-UX-002 | Low | `crates/miniestro/src/report.rs:447` | Mobile media query hides `.file` and `.tags` below 640px, removing file paths and tags from the report on small screens. | Keep file/tag information reachable on mobile through wrapping or an expandable detail instead of `display:none`. | S | |

### CLEAN

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-CLEAN-001 | Medium | `crates/miniestro/src/runner.rs:340` | `exec` is a 445-line monolith mixing command dispatch, retries, timeout and error formatting. | Extract cohesive command handlers/helpers and keep `exec` as dispatch plus shared orchestration. | M | |
| F-CLEAN-002 | Medium | `crates/miniestro/src/runner.rs:1532` | A doc comment for `bar_cover` is attached to `keyboard_key` (line 1540) instead of the helper it describes (line 1581). | Move the doc comment to the intended function and verify docs build cleanly. | S | |
| F-CLEAN-003 | Medium | `crates/miniestro/src/web.rs:2768` | `WebDevice::swipe` is a 187-line function handling gesture parsing, browser commands and waits inline. | Extract gesture parsing/command execution and leave `swipe` as a short orchestration function. | M | |
| F-CLEAN-004 | Medium | `crates/miniestro/src/web.rs:664` | `WebDevice::on_event` is a 150-line event handler with many inline branches. | Extract per-event handlers and keep `on_event` as a dispatcher. | M | |
| F-CLEAN-005 | Medium | `crates/miniestro/src/web.rs:353` | `WebDevice` is a roughly 2,300-line god class (impl blocks and methods) combining browser transport, CDP events, selectors, input and reporting. | Split `WebDevice` into focused modules (transport/events, browser lifecycle, input/selectors) with characterization tests. | L | |
| F-CLEAN-006 | Medium | `crates/miniestro/src/flow.rs:442` | `command()` is a 246-line match handling all flow command parsing in one function. | Split parsing into per-command-family helpers and keep the top-level match thin. | M | |
| F-CLEAN-007 | Medium | `crates/miniestro/src/main.rs:1146` | `run_on_device` takes 10 parameters and suppresses `clippy::too_many_arguments` instead of modelling the run request. | Introduce a run-options struct and remove the lint allowance. | S | |
| F-CLEAN-008 | Medium | `crates/miniestro-bench/src/summary.rs:311` | `render_fragment` is a 326-line HTML rendering function mixing layout, data access and formatting. | Extract section renderers/builders and keep `render_fragment` as composition. | M | |
| F-CLEAN-009 | Medium | `crates/miniestro-bench/src/scores.rs:251` | `compute_scores` is a 273-line function mixing score aggregation, ranking and medal logic. | Extract scoring stages and keep `compute_scores` as orchestration. | M | |
| F-CLEAN-010 | Medium | `agent/ios/Agent/Responder.swift:47` | `Responder.swift` combines command dispatch and many device actions in one large type. | Split dispatch from action handlers into focused types/extensions. | M | |
| F-CLEAN-011 | Medium | `agent/ios/Agent/Responder.swift:606` | `hideKeyboard` is a 130-line method with nested control flow and multiple fallback strategies. | Extract strategy helpers and keep `hideKeyboard` as a short sequence. | S | |
| F-CLEAN-015 | Medium | `crates/miniestro/src/runner.rs:1763` | `scroll_until_visible` is a 265-line function combining direction math, waits and selector retries. | Extract direction/scroll/retry helpers and keep the main loop readable. | M | |
| F-CLEAN-012 | Low | `crates/miniestro/src/runner.rs:1448` | A repeated 300 ms literal appears across wait/timeout call sites without a named constant. | Introduce a named constant or config helper for the repeated duration. | S | |
| F-CLEAN-013 | Low | `crates/miniestro/src/screen.rs:442` | The private serde `Node` struct uses one- and two-letter field names, obscuring protocol fields. | Rename serde fields to clear names with explicit `#[serde(rename = ...)]` where wire names must stay short. | S | |
| F-CLEAN-014 | Low | `crates/miniestro/src/web.rs:444` | Constructor/helper parameters are positional boolean flags, making call sites hard to read and easy to misorder. | Replace boolean flag parameters with named options/config enums. | S | |

### DEAD

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-DEAD-001 | Low | `crates/miniestro/src/screen.rs:14` | `pub const LONG_CLICKABLE` is declared but unused in the Rust host; the Java agent has its own constant. | Remove the unused Rust constant or use it in flag conversion and tests. | S | |
| F-DEAD-002 | Low | `crates/miniestro/src/args.rs:82` | `flatten_debug_output` and `headless` fields are parsed into `TestArgs`/`LintArgs` (lines 56, 81, 82, populated at 660–666) but never read anywhere. | Remove the dead fields or wire them to their intended behavior. | S | |
| F-DEAD-003 | Low | `bench/web/phone.mjs:5` | `export function phone()` is unreferenced, and `bench/ci/peak-procs.sh` (line 2) is an orphan script not referenced by bench or CI. | Delete the orphan module/script or wire them into the harness with tests; record in cleanup task. | S | |

### TEST

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-TEST-001 | High | `crates/miniestro/tests/device_agent.rs:19` | Device and browser suites silently return early when env vars are absent — all 31 `device_agent` tests, 80 guards in `device_ios` and 86 in `device_web` — so a green 1445-test run includes suites that executed zero assertions. | Replace silent returns with explicit skip accounting or dedicated CI jobs so missing hardware/browser environment is visible and reported as skipped. | M | |
| F-TEST-002 | Medium | `crates/miniestro/src/android_device.rs:1351` | Device-free host logic in hardware backends (`set_orientation` :1351, `open_notifications` :1550, `start_recording` :1586, `stop_recording` :1608, `device.rs:147`, `ios.rs:2082`) is exercised only by env-skipped device tests, leaving `device.rs` at 47.93% and `android_device.rs` at 63.74% locally. | Add stand-in/FakeDevice tests for retry/error branches of these methods, leaving only the final adb/device call untested. | L | |
| F-TEST-003 | Medium | `.github/coverage-floor:1` | The coverage floor is stale at 89.0 while CI measured 89.526% lines and the repo rule requires raising it to the new figure rounded down (89.5). | Raise `.github/coverage-floor` to 89.5 and add a documented check/step for floor rounding. | S | Also: CI |
| F-TEST-004 | Medium | `crates/miniestro-bench/src/main.rs:136` | CLI entry points are largely uncovered (`crates/miniestro/src/main.rs:22` 40.27% lines; `miniestro-bench` `ab`:136, `merge`:137, `readme`:155, `report`:202 lack end-to-end tests). | Extract subcommand bodies into testable library functions and add integration tests for each subcommand and error path. | M | |
| F-TEST-005 | Medium | `crates/miniestro/tests/device_agent.rs:358` | The two ignored tests hide a non-test memory probe (`agent_memory`, lines 358–360, prints RSS with no assertions) and a known keyboard-hide gap (`device_ios.rs:639–640`) that never runs in CI. | Convert the memory probe to a bounded assertion or bench tool, and track the keyboard gap as an explicit known-failing test. | S | |
| F-TEST-006 | Medium | `crates/miniestro/tests/runner.rs:2025` | Non-device tests rely on tight wall-clock assertions and real sleeps (`runner.rs:2025` <800 ms, `runner.rs:2082` <150 ms, `miniestro-bench/tests/schedule.rs:876–880` 1900–3300 ms, `miniestro-bench/tests/timing.rs:215` <50 ms), risking CI flakes. | Inject a clock/step scheduler or assert recorded elapsed step durations/state transitions instead of process wall time. | M | |
| F-TEST-007 | Medium | `crates/miniestro/tests/device_safari.rs:41` | Safari integration coverage runs only on macOS with `MINIESTRO_WEB=1` and safaridriver enabled, while gating coverage runs on `ubuntu-latest`, so the Safari path is never exercised by gating CI. | Add a macOS Safari smoke job to CI or promote Safari host logic to deterministic mocked unit tests counted by coverage. | M | |
| F-TEST-008 | Low | `crates/miniestro/tests/ios_host.rs:567` | Several tests assert exact internal sequences/fields or generated script text (`ios_host.rs:567–572`, `device_web.rs:1164,1180`, `android_unit.rs:213–221`), coupling tests to implementation details. | Assert observable outcomes and invariants (screen result, bounded request count, required command semantics) instead of exact ordering/field names/script text. | S | |

### CI

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-CI-001 | High | `.github/workflows/ci.yml:40` | The `Format` step (`cargo fmt --all --check`) fails on 16 files and is ordered before clippy, so the latest `ci` run on `main` is red and blocks clippy/tests visibility. | Run `cargo fmt --all`, commit formatting, and keep the fmt gate before clippy. | S | |
| F-CI-002 | High | `.github/workflows/ios.yml:52` | The iOS workflow pins `RUST_TOOLCHAIN: "1.99.1"` (`ios-bench.yml:32` too) below the workspace MSRV 1.100, causing `rustc 1.99.1 is not supported` failures. | Set iOS/iOS-bench toolchain pins to 1.100 (or derive from `Cargo.toml`) and verify CI. | S | |
| F-CI-003 | High | `.github/workflows/ios.yml:99` | The committed Xcode project is stale against `project.yml`; the workflow's diff check fails, so iOS CI is red even with a valid toolchain. | Regenerate `MiniestroAgent.xcodeproj` with XcodeGen and commit it; keep the CI staleness diff. | S | |
| F-CI-004 | Medium | `.github/workflows/ios.yml:5` | `ios.yml` has `push` and `workflow_dispatch` triggers only, with no `pull_request` trigger, so iOS changes are not gated before merge. | Add a `pull_request` trigger (with suitable path filters) and concurrency cancellation for PRs. | S | |
| F-CI-006 | Medium | `.github/workflows/web.yml:30` | In the latest `web` run on `main`, three macOS/safari jobs were cancelled with no steps executed; the workflow is red on the default branch. | Diagnose the macOS/safari cancellation (runner capacity/concurrency), adjust matrix/runner selection, and verify the next `web` run completes green. | M | |
| F-CI-007 | Medium | `repo-wide` (no pre-commit config found) | No pre-commit hooks exist in the repository (no `.pre-commit-config.yaml` or `pre-commit`/`lefthook` config), so formatting/lint/secret/license failures are caught only after pushing to CI. | Install pre-commit hooks for fmt/clippy/secret/dependency checks using devops-pipeline conventions. | S | |
| F-CI-008 | Medium | `.github/workflows/web.yml:10` | Path filters in `web.yml`, `ios.yml:7` and `firefox-android.yml:7–13` omit shared manifests/lockfile/rustfmt and the shared `.github/actions/ffmpeg-linux` action, so dependency/action changes skip those workflows. | Expand path filters to include `Cargo.toml`, `Cargo.lock`, `rustfmt.toml` and shared workflow/action files. | S | |
| F-CI-009 | Medium | `.github/workflows/release.yml:7` | The release job publishes binaries on any `v*` tag or manual run without verifying tag/version agreement or running tests before upload. | Add tag-to-`Cargo.toml` version check and test/fmt/clippy gate before the publish job. | S | |
| F-CI-011 | Medium | `.github/workflows/coverage.yml:1` (no top-level `permissions:`; 11 of 12 workflows lack one) | Eleven of twelve workflows lack a top-level least-privilege `permissions` block and inherit repository default token scopes. | Add `permissions: contents: read` at workflow top level and grant only extra scopes needed by individual jobs. | S | Also: SEC |
| F-CI-010 | Low | `.github/workflows/ci.yml:16` | CI uses floating `stable` toolchain and `*-latest` runner labels without pinning, so toolchain/runner drift can break builds without code changes. | Pin Rust toolchain to a specific version and prefer pinned runner images where supported. | S | |

*Cross-reference (not counted): See `F-TEST-003` — also a CI issue (same `.github/coverage-floor:1` evidence).*

### SEC

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-SEC-001 | High | `bench/ci/setup-linux.sh:26` | Bench/CI setup downloads and executes third-party release archives (speedrun piped to `tar` at line 26, Maestro zips, Chromium/Chrome downloads) without checksum or signature verification. | Pin SHA-256 hashes and verify every downloaded archive before extraction/execution; fail on mismatch. | M | |
| F-SEC-003 | Medium | `.github/workflows/release.yml:141` | Release uploads unsigned binaries with no SHA-256 checksums or provenance, and README install snippets do not verify assets. | Generate `SHA256SUMS` and provenance/signature attestations during release, upload them, and document checksum verification. | M | |
| F-SEC-004 | Medium | `crates/miniestro/src/runner.rs:806` | Subflow env values loaded by `run_file` are expanded and set in JS but never passed to `keep_secret` (unlike `with_env` at :790), so subflow secrets are not masked in reports/errors. | Call `self.keep_secret(k, &v)` after expanding each subflow config env value. | S | |
| F-SEC-005 | Medium | `.github/workflows/coverage.yml:83` | `github.base_ref` is interpolated directly into a shell command (`origin/${{ github.base_ref }}`); branch names can contain quotes, backticks or `$()`, allowing shell injection on PR runners. | Pass the base ref through a step env variable and quote it as `"$BASE_REF"` in the diff-cover command. | S | |

*Cross-reference (not counted): See `F-CI-011` — also a SEC issue (missing workflow permissions; higher Medium severity kept).*

### DOCS

| ID | Severity | Evidence | Problem | Fix direction | Effort | Also |
|---|---|---|---|---|---|---|
| F-DOCS-003 | Medium | `README.md:369` | Install snippets use `V=v0.1.1` while `Cargo.toml:12` declares 0.1.2, `CLAUDE.md:6` still says `V=v0.1.0`, and the repo has no tags/releases, so documented install URLs do not resolve. | Align version/tag references across README/CLAUDE/install snippets and document/publish the latest tag via doc-manager and release process. | S | |
| F-DOCS-001 | Low | `README.id.md:6` | Indonesian README badge says `rust-2021` while workspace edition is 2024 (`Cargo.toml:13`) and README.md:6 says 2024. | Change the badge to `rust-2024`. | S | |
| F-DOCS-004 | Low | `CLAUDE.md:15` | `CLAUDE.md` records a dated local coverage figure of 83.3% lines while the measured at-audit figure is 83.93% lines (83.30% functions). | Update or de-date the coverage note and point to `.github/coverage-floor` for the enforced floor. | S | |
| F-DOCS-005 | Low | `.github/workflows/ci.yml:66` | An inline CI comment references `Task 5.3 replaces serde_yaml` from a removed plan, leaving a dangling project reference. | Replace the comment with the current reason/issue link when removing the RUSTSEC ignore. | S | |
| F-DOCS-006 | Low | `docs/benchmark.md:131` | Methodology says "The 56 feature events count once" while `bench/features.json` defines 134 features (41 with differing support), so the count is stale. | Derive the feature count from `bench/features.json` or state it generically in both benchmark docs. | S | |
| F-DOCS-007 | Low | `docs/perf-backlog.md:186` | Perf-backlog item 89 describes clap subcommand parsing and clap feature tuning although clap has been removed (hand-written parser in `args.rs:2`). | Mark item 89 obsolete or remove it (and stale clap/install-size items) via doc-manager. | S | |
| F-DOCS-008 | Low | `docs/cpu-mem-backlog.md:25` | The baseline table lists install sizes 4.9 MB/4.2 MB while `docs/install-size-backlog.md:29-30` records 2,223,104 B/2,229,392 B. | Refresh the table from current results or label it as a historical snapshot. | S | |
| F-DOCS-010 | Low | `README.md:130` | Build docs mention only `ANDROID_HOME` and JDK 17+, omitting `ANDROID_SDK_ROOT` and `JAVA_HOME` which `build.rs:3` accepts. | Document both accepted environment variable alternatives in both READMEs. | S | |
| F-DOCS-011 | Low | `README.md:95` | Command table lists `miniestro skills [--print]` but omits `--dir DIR` and the default install path exposed by `args.rs:271,314`. | Add `--dir` and the default install path to the command table in both READMEs. | S | |
| F-DOCS-012 | Low | `README.md:163` | CI table omits the `benchmarks` and `audit` jobs in `ci.yml` and the `workflow_dispatch` triggers on web/firefox-android workflows. | Add missing jobs/triggers to the CI tables in both READMEs. | S | |
| F-DOCS-015 | Low | `README.md:350` | README says the iOS field "runs the same way; see docs/benchmark.md", while `benchmark.md:236` says the Windows/iOS fields have not been run. | Rephrase to state the iOS field has not been run yet and matches `docs/benchmark.md`. | S | |

## Cross-cutting patterns

- **Silent env-gated test skips** — device/browser suites pass trivially without `MINIESTRO_DEVICE`/`MINIESTRO_WEB` (31 guards in `device_agent.rs`, 80 in `device_ios.rs`, 86 in `device_web.rs`), hiding whole suites from the 1445-test green count and lowering confidence in device code (`F-TEST-001`, `F-TEST-002`, `F-TEST-007`).
- **Wall-clock timing assertions in tests** — 8 timing/sleep assertions (`runner.rs:2025,2082`, `schedule.rs:876–880`, `timing.rs:215`) make non-device tests sensitive to loaded CI runners (`F-TEST-006`).
- **Protocol parsers trust lengths/tokens before bounds checks** — Android and iOS agents and `adb_wire` allocate or parse attacker-controlled frame data before authentication/bounds enforcement (`F-BUG-002`, `F-BUG-004`, `F-BUG-005`).
- **CI drift from workspace and least privilege** — workflow toolchain pins, path filters, action majors, missing permissions and canceled macOS jobs do not match the workspace state (`F-CI-002`, `F-CI-003`, `F-CI-008`, `F-CI-010`, `F-CI-011`, `F-DEP-024`, `F-DEP-025`, `F-DEP-026`, `F-DEP-027`).
- **Third-party downloads and release artifacts are unverified** — bench setup scripts execute downloaded tools and release publishing uploads unsigned binaries without checksums/provenance (`F-SEC-001`, `F-SEC-003`).
- **Monolithic functions and god classes** — runner/web/flow/bench/Swift code contains long functions and a ~2,300-line `WebDevice` type that concentrate change risk (`F-CLEAN-001`, `F-CLEAN-003`, `F-CLEAN-004`, `F-CLEAN-005`, `F-CLEAN-006`, `F-CLEAN-008`, `F-CLEAN-009`, `F-CLEAN-010`, `F-CLEAN-011`, `F-CLEAN-015`).
- **Stale docs/backlog claims** — version tags, coverage, benchmark feature counts and backlog items drifted from code/manifests (`F-DOCS-001`, `F-DOCS-003`, `F-DOCS-004`, `F-DOCS-006`, `F-DOCS-007`, `F-DOCS-008`, `F-DOCS-012`).
- **Hot-path allocation and recompute in agents/selectors** — Android tree serialization, idle polling and web selector caches repeatedly allocate/clone or rebuild state (`F-PERF-001`, `F-PERF-002`, `F-PERF-003`, `F-PERF-004`, `F-PERF-006`, `F-PERF-009`).

## Artifacts written

| File | Why |
|---|---|
| `MODERNIZATION_REPORT.md` | this report |
| `MODERNIZATION_PLAN.md` | derived plan |
| `target/` | probe byproduct — `cargo build/test/clippy/llvm-cov` touched the existing gitignored build directory; no tracked file changed |

`CODE_REVIEW.md` was not written: the installed `code-review` skill has no `mode:review` or `mode:perf`, so BUG/PERF were audited inline instead of invoking that writing delegate.

**Tracked files modified: 0** — pre-run `git status --porcelain` and `git diff` snapshots are empty; all tracked files remain untouched, with only the two declared untracked report files added.

## Limitations

- **Reduced-depth delegated dimensions:** `BUG`, `PERF` and `UX` were audited inline because the installed `code-review` skill exposes no `mode:review`/`mode:perf` and the `dont-make-me-think` review was run as a static source review (no live browser, screenshot, keyboard or screen-reader interaction). CLEAN, DEAD, TEST, CI, SEC and DOCS are expected to be inline for this read-only audit.
- **Dependency tooling:** `cargo-outdated` was not installed; latest crate versions were queried read-only from the crates.io API and GitHub Actions versions from the GitHub API. `asm` could not resolve curated skill names. Context7 MCP was unavailable and upstream migration guides were not fetched, so all W4 major tasks are marked **spike required**.
- **Preflight script limitation:** `dep_scan.sh` at the repository root covered all three workspace members through the shared `Cargo.lock`; per-member scans could not resolve Cargo workspace inheritance and reported false "couldn't load Cargo.lock"/no-runtime results. This is recorded as a tooling limitation, not a repository finding.
- **Coverage scope:** local coverage (`cargo +stable llvm-cov --workspace`) ran workspace tests only (83.93% lines, 83.30% functions, 80.58% regions) and omitted the real-Chrome/Firefox web suites; the baseline 89.53% line figure comes from CI run 49652525844. Android/iOS device tests were not run locally (no device/simulator), and their suites early-return without env variables (`F-TEST-001`).
- **CI observations:** `cargo fmt --all --check` failed locally on 16 files; CI status is from `gh run view` at audit time. The three cancelled macOS/safari jobs in the latest `web` run show no executed steps and their root cause could not be determined from local metadata. Git history has only 2 squashed commits, so historical secret/bug archaeology was limited to that history.
- **Coverage of agent sources:** Java Android and Swift iOS agent sources were inspected for specific findings but not exhaustively line-by-line; Android/iOS device behavior was assessed statically and through existing host tests only.

## Validation summary

- Round 1 `plan-validator` (fresh context): all 97 finding citations checked; 3 wrong-line dependency citations were fixed (now `crates/miniestro/Cargo.toml:25,26,43`); plan M3 wording, task tethers, and report wave-table references were corrected.
- Round 2 `plan-validator` (fresh context): 141 citations checked and 141 resolved (0 wrong-line, 0 missing); counts reconcile (0 Critical / 9 High / 57 Medium / 31 Low = 97, 87 closed + 10 deferred); no orphaned Critical/High findings; no dangling task IDs or cycles; recomputed critical path matches stated `Pre.1 → Pre.2 → 0.4 → 0.8 → 1.1 → 2.5 → 3.5 → 3.8 → 4.1 → 4.9 → 5.4 → 5.5 → 5.10 → 6.1 → 6.7` (24 days, S=1/M=2). All round-1 must-fix and should-fix items were addressed before finalizing; remaining validator notes were non-blocking wording/evidence-presentation improvements.

## Next step

The plan derived from this report: [`MODERNIZATION_PLAN.md`](./MODERNIZATION_PLAN.md).

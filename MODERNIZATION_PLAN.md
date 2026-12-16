# Modernization Plan — miniestro

Derived from [`MODERNIZATION_REPORT.md`](./MODERNIZATION_REPORT.md) · **Baseline at audit:** AMBER  
**Test command of record:** `cargo test --locked --workspace` · **Pass rate at audit:** 1445 passed / 0 failed / 2 ignored

Every P0–P4 task's acceptance criteria include "`cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)". Pre tasks assert only documented install/run notes and create-or-update of `CLAUDE.md` / `AGENTS.md`; the baseline-green assertion applies to P0–P4 tasks. Effort/duration mapping for the critical path: **S = 1 day, M = 2 days; no L tasks**. Delegate skills (`/agent-config update|create`, `/devops-pipeline`, `/security-setup`, `/test-coverage`, `code-review mode cleanup`, `code-review mode clean`, `/doc-manager`) are named for the user to run later; the audit never invoked them.

## At a glance

| Phase | Sprints | Tasks | Closes | Milestone |
|---|---:|---:|---|---|
| Pre Agent environment | 1 | 3 | — (enables ME) | ME |
| P0 Stabilize | 1 | 8 | 4 High, 4 Medium | M0 |
| P1 Secure & Patch | 2 | 10 | 2 High, 11 Medium, 7 Low | M1 |
| P2 Modernize | 1 | 8 | 2 High, 9 Medium, 1 Low | M2 |
| P3 Clean & Harden | 2 | 19 | 1 High, 18 Medium, 7 Low | M3 |
| P4 Polish | 1 | 7 | 7 Medium, 14 Low | M4 |
| **Total** | **8** | **55** | **9 High, 49 Medium, 29 Low closed; 10 Deferred** | **ME–M4** |

**Critical path:** Pre.1 → Pre.2 → 0.4 → 0.8 → 1.1 → 2.5 → 3.5 → 3.8 → 4.1 → 4.9 → 5.4 → 5.5 → 5.10 → 6.1 → 6.7 (24 days under S=1, M=2). Nothing in P0–P4 starts before `ME`; nothing in P1+ starts before `M0`; nothing in P2 starts before `M1`; nothing in P3 starts before `M2`; nothing in P4 starts before `M3`.

## Phase Pre

**Goal:** make the project environment agent-runnable without unwritten context · **Milestone ME: `CLAUDE.md` updated via `/agent-config update`, `AGENTS.md` created via `/agent-config create`, and Pre.1 notes document the recorded build/test commands and environment.**

### Sprint Pre — Agent-runnable environment

#### Task Pre.1: Document the agent-runnable environment

**Description**: Create `docs/agent-environment.md` with the recorded toolchain/build/test commands, required environment variables (`ANDROID_HOME` or `ANDROID_SDK_ROOT`, optional `JAVA_HOME`, `MINIESTRO_AGENT_JAR`, `MINIESTRO_DEVICE`, `MINIESTRO_WEB`, `MINIESTRO_CHROME`), Rust MSRV 1.100, baseline pass bar (1445 passed / 0 failed / 2 ignored), coverage commands (`cargo +stable llvm-cov --workspace` plus web run), and the repo etiquette that changes are test-first and `--locked` is used. Serves milestone ME; does not assert green.

**Closes**: — (milestone-enabling: ME)

**Acceptance Criteria**:
- [ ] `docs/agent-environment.md` exists and records the toolchain, required/optional env vars, and the exact build (`cargo build --locked`) and test (`cargo test --locked --workspace`) commands with the audit baseline numbers.
- [ ] `docs/agent-environment.md` lists every env var used by the build/test/device commands (`ANDROID_HOME`/`ANDROID_SDK_ROOT`, `JAVA_HOME`, `MINIESTRO_AGENT_JAR`, `MINIESTRO_DEVICE`, `MINIESTRO_WEB`, `MINIESTRO_CHROME`) and the `cargo build --locked` / `cargo test --locked --workspace` commands; commands may still be red until P0.

**Dependencies**: None

**Effort**: S

**Verify**: `test -s docs/agent-environment.md && grep -q 'cargo test --locked --workspace' docs/agent-environment.md`

#### Task Pre.2: Update CLAUDE.md via /agent-config update

**Description**: `CLAUDE.md` exists at the repo root; run the planned `/agent-config update` targeting `CLAUDE.md` to improve it against agent-config checklists, keep the recorded build/test commands, and correct stale pointers (e.g. install tag/coverage note) without rewriting project facts by hand. Serves milestone ME.

**Closes**: — (milestone-enabling: ME)

**Acceptance Criteria**:
- [ ] `CLAUDE.md` exists at the repo root and names the recorded build and test commands (`cargo build --locked`, `cargo test --locked --workspace`).
- [ ] The update was produced by the planned `/agent-config update` invocation, not by running `/agent-config` during the audit.

**Dependencies**: Pre.1

**Effort**: S

**Verify**: run `/agent-config update` targeting CLAUDE.md, then `test -f CLAUDE.md && grep -q 'cargo test --locked --workspace' CLAUDE.md`

#### Task Pre.3: Create AGENTS.md via /agent-config create

**Description**: `AGENTS.md` is absent at the repo root; run the planned `/agent-config create` targeting `AGENTS.md` so an agent can follow project etiquette and the Pre.1 notes. Serves milestone ME.

**Closes**: — (milestone-enabling: ME)

**Acceptance Criteria**:
- [ ] `AGENTS.md` exists at the repo root (created via `/agent-config create`).
- [ ] `AGENTS.md` exists and its content passes the `/agent-config create` checklist output (no build/test command duplication: recorded commands stay in Pre.1 notes and `CLAUDE.md`).

**Dependencies**: Pre.1

**Effort**: S

**Verify**: run `/agent-config create` targeting AGENTS.md, then `test -f AGENTS.md`

## Phase P0

**Goal:** restore baseline-green gates and make CI reproduce the clean-checkout baseline · **Milestone M0: clean checkout builds, `cargo test --locked --workspace` is green at ≥ 1445 passed / 0 failed / ≤ 2 ignored, fmt/clippy pass, and latest main CI workflows are green.**

### Sprint 0 — Stabilize baseline and CI

#### Task 0.1: Fix formatting drift so the format gate passes

**Description**: Run `cargo fmt --all` to fix the 16 failing files reported by `F-CI-001`, commit the formatting-only change, and keep the `Format` step before clippy in `.github/workflows/ci.yml`.

**Closes**: `F-CI-001`

**Acceptance Criteria**:
- [ ] `cargo fmt --all --check` exits 0 on the repository.
- [ ] `.github/workflows/ci.yml` still runs `cargo fmt --all --check` before clippy.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: Pre.2, Pre.3

**Effort**: S

**Verify**: `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace`

#### Task 0.2: Align iOS toolchain pins with workspace MSRV

**Description**: Update `RUST_TOOLCHAIN` in `.github/workflows/ios.yml` and `.github/workflows/ios-bench.yml` from `1.99.1` to the workspace MSRV `1.100` (or derive it consistently) to close `F-CI-002`.

**Closes**: `F-CI-002`

**Acceptance Criteria**:
- [ ] `.github/workflows/ios.yml` and `.github/workflows/ios-bench.yml` no longer contain `1.99.1`; both pin a toolchain compatible with `rust-version = "1.100"`.
- [ ] The next `ios.yml` run reports Rust 1.100+ and does not fail with `rustc 1.99.1 is not supported`.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: Pre.2, Pre.3

**Effort**: S

**Verify**: `grep -R '1.99.1' .github/workflows/ios.yml .github/workflows/ios-bench.yml; test $? -eq 1 && cargo test --locked --workspace`

#### Task 0.3: Regenerate committed Xcode project and keep staleness check

**Description**: Regenerate `agent/ios/Agent/MiniestroAgent.xcodeproj` from `project.yml` with XcodeGen so the diff check at `.github/workflows/ios.yml:99` passes, closing `F-CI-003`; run on macOS or in the macOS CI job.

**Closes**: `F-CI-003`

**Acceptance Criteria**:
- [ ] Generated `MiniestroAgent.xcodeproj` matches a fresh `xcodegen generate` (the CI diff at `.github/workflows/ios.yml:99` exits 0).
- [ ] The iOS workflow's Xcode project staleness step passes on the next CI run.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: Pre.2, Pre.3

**Effort**: S

**Verify**: `cd agent/ios && xcodegen generate && git diff --exit-code MiniestroAgent.xcodeproj && cd ../.. && cargo test --locked --workspace`

#### Task 0.4: Fix shard-split zero-flow false green and add regression test

**Description**: At `crates/miniestro/src/main.rs:981-983`, reject shard indices that select zero devices/flows instead of silently taking an empty serial list and exiting 0; add a regression test that fails on the old behavior (`F-BUG-001`).

**Closes**: `F-BUG-001`

**Acceptance Criteria**:
- [ ] A shard index with no selected serials exits non-zero (or returns a non-green result) instead of reporting success with zero flows.
- [ ] A regression test in the miniestro test suite covers shard-split out-of-range input and fails against the old `.take(shards)` behavior.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: Pre.2, Pre.3

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 0.5: Fix workflow triggers and path filters

**Description**: Add a `pull_request` trigger to `.github/workflows/ios.yml` (`F-CI-004`) and include shared manifests/lockfile/rustfmt and `.github/actions/ffmpeg-linux` in path filters of `web.yml`, `ios.yml` and `firefox-android.yml` (`F-CI-008`), following `/devops-pipeline` workflow conventions.

**Closes**: `F-CI-004`, `F-CI-008`

**Acceptance Criteria**:
- [ ] `ios.yml` has a `pull_request` trigger in addition to push/manual, with PR concurrency cancellation.
- [ ] Path filters in `web.yml:10,12`, `ios.yml:7` and `firefox-android.yml:7-13` include `Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `.github/actions/ffmpeg-linux/**`, and the shared workflow files.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: Pre.2, Pre.3

**Effort**: S

**Verify**: `grep -n 'pull_request' .github/workflows/ios.yml && grep -nE 'Cargo.lock|rustfmt.toml|ffmpeg-linux' .github/workflows/web.yml .github/workflows/ios.yml .github/workflows/firefox-android.yml && cargo test --locked --workspace`

#### Task 0.6: Add pre-commit quality gates via devops-pipeline

**Description**: Use the planned `/devops-pipeline` skill to add local pre-commit hooks covering formatting, clippy, secret scanning and dependency checks, closing `F-CI-007`; the audit did not install hooks.

**Closes**: `F-CI-007`

**Acceptance Criteria**:
- [ ] A pre-commit configuration exists at the repo root and runs formatting/clippy plus secret and dependency checks on staged changes.
- [ ] Running the configured hook command on the clean tree exits 0.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: Pre.2, Pre.3

**Effort**: S

**Verify**: run `/devops-pipeline` for pre-commit hooks, then `test -f .pre-commit-config.yaml && cargo test --locked --workspace`

#### Task 0.7: Stabilize the web macOS/safari workflow

**Description**: Diagnose why the three macOS/safari jobs in the latest `web.yml` run were cancelled with no steps executed, adjust the matrix/concurrency/runner selection, and verify the next push run on `main` completes all jobs (`F-CI-006`).

**Closes**: `F-CI-006`

**Acceptance Criteria**:
- [ ] The diagnosis (root cause or documented infrastructure cause with run link) is recorded in the task/PR.
- [ ] The next `web.yml` run on `main` has no cancelled macOS/safari job and the workflow conclusion is success.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: Pre.2, Pre.3

**Effort**: M

**Verify**: `gh run list --workflow=web.yml --branch main --limit 1 --json conclusion,status,url && cargo test --locked --workspace`

**Resolved 2026-12-16**: infrastructure, not code. Run [49652525898](https://github.com/panicDev/miniestro/actions/runs/49652525898) started 21:32:04 and finished 21:47:04 with `chrome (macos-latest, chrome)`, `chrome (macos-latest, headless-shell)` and `safari` all `cancelled`, each with `runner_name: ""` and `steps: []`: GitHub never handed the jobs to a macOS runner, so nothing in the workflow ran. No matrix, concurrency or runner-selection change was warranted; the next push run [49746193664](https://github.com/panicDev/miniestro/actions/runs/49746193664) completed every job and the workflow concluded success. What became of `web.yml` in this milestone is the path filters in task 0.5, so edits to `Cargo.toml`, `Cargo.lock` or the ffmpeg action re-run it.

#### Task 0.8: Verify clean-checkout M0 CI gate

**Description**: Milestone-enabling M0: confirm a clean checkout builds, the suite is green at the recorded bar, formatting/lint gates pass, and the latest `ci`, `ios`, `web` and `coverage` runs on `main` are green after Tasks 0.1–0.7.

**Closes**: — (milestone-enabling: M0)

**Acceptance Criteria**:
- [ ] `cargo build --locked` and `cargo test --locked --workspace` succeed from a clean checkout at ≥ 1445 passed / 0 failed / ≤ 2 ignored, and `cargo fmt --all --check` exits 0.
- [ ] Latest `main` runs for `ci.yml`, `ios.yml`, `web.yml` and `coverage.yml` are green (no failed or cancelled jobs).
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7

**Effort**: S

**Verify**: `cargo build --locked && cargo fmt --all --check && cargo test --locked --workspace && gh run list --branch main --limit 10 --json workflowName,conclusion,url`

## Phase P1

**Goal:** close security weaknesses and ship the W1 security/publication fixes plus the W2 patch/minor batch · **Milestone M1: `cargo audit --json` reports zero vulnerabilities, direct dependencies have no remaining patch/minor updates, all High SEC/BUG tasks are closed, and baseline-green holds.**

### Sprint 1 — Security boundaries and protocol hardening

#### Task 1.1: Harden agent and adb frame bounds and auth

**Description**: Fix the Android hello parse-before-auth crash (`F-BUG-002`), the iOS bridge unauthenticated unbounded read and empty default token (`F-BUG-004`), and unbounded frame/shell buffers in `adb_wire.rs`/`Shell.java` (`F-BUG-005`): fail closed on malformed/large frames without killing the agent.

**Closes**: `F-BUG-002`, `F-BUG-004`, `F-BUG-005`

**Acceptance Criteria**:
- [ ] Android and iOS agents reject malformed or oversized frames before allocating the declared length and without terminating the agent process.
- [ ] `adb_wire`/`Shell` enforce a maximum size and return an error instead of allocating unbounded buffers; tests cover malformed/oversized/empty-token cases.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 1.2: Harden iOS state file, token generation and log filename

**Description**: Close `F-BUG-003`: write the iOS host state file with mode 0600, generate a 128-bit token, and keep token material out of `agent_log_path` filenames.

**Closes**: `F-BUG-003`

**Acceptance Criteria**:
- [ ] Unit tests assert the iOS state file is created with mode 0600, the token has 128 bits of randomness, and `agent_log_path` contains no token prefix.
- [ ] The iOS token uses 128 bits of randomness and `agent_log_path` contains no token prefix.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: S

**Verify**: `cargo test --locked --workspace`

#### Task 1.3: Bound runShell timeout, process tree and output

**Description**: Close `F-BUG-006`: kill the full process tree on timeout, cap captured output, and join reader threads so timing-out `runShell` cannot leak children/threads or grow memory without bound.

**Closes**: `F-BUG-006`

**Acceptance Criteria**:
- [ ] A regression test with a child and grandchild process asserts timeout terminates the process tree, joins reader threads, and returns an error when captured output exceeds the bound.
- [ ] Captured stdout/stderr is bounded by an explicit limit and returns an error when exceeded, verified by the regression test.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 1.4: Confine output_file paths and stop recordings on Drop

**Description**: Close `F-BUG-007` by rejecting `..`/absolute escapes in `output_file` paths and `F-BUG-008` by stopping active recordings in `Drop` for Android and iOS devices.

**Closes**: `F-BUG-007`, `F-BUG-008`

**Acceptance Criteria**:
- [ ] An `output_file` containing traversal components is rejected or confined inside the debug output directory, with a regression test.
- [ ] A unit test with a fake/stand-in device asserts dropping an Android or iOS device stops an active recording for both backends.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 1.5: Mask subflow secrets and quote the coverage base ref

**Description**: Close `F-SEC-004` by calling `keep_secret` for subflow config env values in `run_file`, and `F-SEC-005` by passing `github.base_ref` through a quoted environment variable in `coverage.yml:83`.

**Closes**: `F-SEC-004`, `F-SEC-005`

**Acceptance Criteria**:
- [ ] Subflow env values loaded from a referenced flow are registered for masking and do not appear unmasked in reports/errors.
- [ ] `.github/workflows/coverage.yml` uses an env variable such as `BASE_REF` and quotes `"$BASE_REF"` in the diff-cover command; no direct `${{ github.base_ref }}` appears in `run:`.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: S

**Verify**: `cargo test --locked --workspace && grep -n 'github.base_ref' .github/workflows/coverage.yml`

### Sprint 2 — Supply chain, release gates and W2 patch/minor

#### Task 2.1: Verify third-party downloads and release artifacts via security-setup

**Description**: Use the planned `/security-setup` skill to pin/verify SHA-256 hashes for setup downloads (speedrun, Maestro, Chromium/Chrome) before extraction/execution (`F-SEC-001`) and to add `SHA256SUMS`/provenance attestations to release publishing plus README verification snippets (`F-SEC-003`).

**Closes**: `F-SEC-001`, `F-SEC-003`

**Acceptance Criteria**:
- [ ] Every downloaded archive executed by bench/CI setup has an expected SHA-256 check that fails on mismatch before extraction or execution.
- [ ] `.github/workflows/release.yml` publishes checksums/provenance alongside binaries and README install snippets show how to verify them.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: M

**Verify**: run `/security-setup`, then `grep -RnE 'sha256|shasum|Get-FileHash|SHA256SUMS' bench/ci .github/workflows/release.yml README.md && cargo test --locked --workspace`

#### Task 2.2: Gate release publishing on version/tag agreement and tests

**Description**: Close `F-CI-009` by making `release.yml` verify the pushed tag matches `Cargo.toml` version and run fmt/clippy/tests before the publish job uploads binaries.

**Closes**: `F-CI-009`

**Acceptance Criteria**:
- [ ] The release workflow fails before upload when `GITHUB_REF_NAME` does not match the workspace version.
- [ ] The publish job depends on a test/lint job that runs `cargo fmt --all --check`, clippy and `cargo test --locked --workspace`.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: S

**Verify**: `grep -nE 'GITHUB_REF_NAME|version|needs:|cargo test' .github/workflows/release.yml && cargo test --locked --workspace`

#### Task 2.3: Apply least-privilege permissions and pin CI toolchains

**Description**: Close `F-CI-011` (also SEC) by adding top-level `permissions: contents: read` to workflows that lack it and granting only extra scopes per job, and `F-CI-010` by pinning the Rust toolchain/runner labels instead of floating `stable`/`*-latest` where supportable.

**Closes**: `F-CI-011`, `F-CI-010`

**Acceptance Criteria**:
- [ ] Every workflow under `.github/workflows/` declares an explicit top-level `permissions:` block (least privilege `contents: read` unless a job needs more).
- [ ] `dtolnay/rust-toolchain` references in CI are pinned to the workspace toolchain version; no workflow relies on an unpinned floating `stable` toolchain.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: S

**Verify**: `for f in .github/workflows/*.yml; do grep -q '^permissions:' "$f" || echo "missing: $f"; done; ! grep -Rn 'rust-toolchain.*# stable' .github/workflows && cargo test --locked --workspace`

#### Task 2.4: Refresh W2 Rust patch/minor dependency batch

**Description**: Close `F-DEP-016`..`F-DEP-021` with one Rust patch/minor batch: update `autocfg` 1.5.2, `cc` 1.14.0, `divan-macros` 0.1.21, `find-msvc-tools` 0.1.18, `indexmap` 2.15.0 and `zlib-rs` 0.6.10 in `Cargo.lock` without mixing any W4 major.

**Closes**: `F-DEP-016`, `F-DEP-017`, `F-DEP-018`, `F-DEP-019`, `F-DEP-020`, `F-DEP-021`

**Acceptance Criteria**:
- [ ] `Cargo.lock` resolves all six packages to the listed patch/minor versions and no major bump is included in this task.
- [ ] `cargo build --locked` and the suite pass after the batch; `cargo tree -d` is unchanged or recorded.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 0.8

**Effort**: S

**Verify**: `grep -A1 -E '^name = "(autocfg|cc|divan-macros|find-msvc-tools|indexmap|zlib-rs)"' Cargo.lock && cargo test --locked --workspace`

#### Task 2.5: Verify M1 security and patch gate

**Description**: Milestone-enabling M1: confirm the security/build tasks 1.1–1.5 and 2.1–2.4 are closed, `cargo audit --json` has no vulnerabilities, and direct dependencies have no remaining patch/minor updates; record that the unmaintained `unsafe-libyaml` warning is cleared by Task 3.6.

**Closes**: — (milestone-enabling: M1)

**Acceptance Criteria**:
- [ ] `cargo audit --json` reports zero entries in `.vulnerabilities.list`; no High/Critical advisory remains.
- [ ] No direct dependency has an available patch/minor update; all High SEC/BUG tasks are closed and baseline-green holds.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 1.1, 1.2, 1.3, 1.4, 1.5, 2.1, 2.2, 2.3, 2.4

**Effort**: S

**Verify**: `cargo audit --json | jq '.vulnerabilities.list | length' && cargo test --locked --workspace`

## Phase P2

**Goal:** upgrade each W4 major in its own task, ordered by blast radius · **Milestone M2: every W4 major is current or deferred with written rationale, duplicates match Deferred, and baseline-green holds.**

### Sprint 3 — W4 major upgrades and M2 gate

#### Task 3.1: Update actions/checkout v4 to v7.0.1

**Description**: W4 major, low blast: update the four `actions/checkout` v4 pins (`ci.yml:29,54,71`; `web.yml:144`) to v7.0.1 full SHA, closing `F-DEP-024`. Migration guide not retrieved — spike required: upstream v5–v7 release notes/CHANGELOG must be reviewed first.

**Closes**: `F-DEP-024`

**Acceptance Criteria**:
- [ ] Migration notes recording the breaking changes between v4 and v7.0.1 from upstream release notes are produced before the pin edits.
- [ ] All `actions/checkout` uses resolve to v7.0.1 (full SHA) and no v4 pin remains.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 2.5

**Effort**: S

**Verify**: `grep -Rn 'actions/checkout@' .github/workflows | sort -u && cargo test --locked --workspace`

#### Task 3.2: Update actions/setup-java v4 to v6.3.0

**Description**: W4 major, low blast: update all seven `actions/setup-java` v4 pins to v6.3.0, closing `F-DEP-025`. Migration guide not retrieved — spike required: review upstream v5–v6 release notes before editing.

**Closes**: `F-DEP-025`

**Acceptance Criteria**:
- [ ] Migration notes for setup-java v4→v6.3.0 are produced before the pin edits.
- [ ] All `actions/setup-java` uses resolve to v6.3.0 full SHA and no v4 pin remains.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 2.5

**Effort**: S

**Verify**: `grep -Rn 'actions/setup-java@' .github/workflows | sort -u && cargo test --locked --workspace`

#### Task 3.3: Update actions/setup-node v4 to v7.2.0

**Description**: W4 major, low blast: update both `actions/setup-node` v4 pins to v7.2.0, closing `F-DEP-026`. Migration guide not retrieved — spike required: review upstream v5–v7 release notes before editing.

**Closes**: `F-DEP-026`

**Acceptance Criteria**:
- [ ] Migration notes for setup-node v4→v7.2.0 are produced before the pin edits.
- [ ] Both `actions/setup-node` uses resolve to v7.2.0 full SHA and no v4 pin remains.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 2.5

**Effort**: S

**Verify**: `grep -Rn 'actions/setup-node@' .github/workflows | sort -u && cargo test --locked --workspace`

#### Task 3.4: Update browser-actions/setup-chrome v1 to v2.2.0

**Description**: W4 major, low blast: update the single `browser-actions/setup-chrome` v1 pin to v2.2.0, closing `F-DEP-027`. Migration guide not retrieved — spike required: review upstream v2 release notes before editing.

**Closes**: `F-DEP-027`

**Acceptance Criteria**:
- [ ] Migration notes for setup-chrome v1→v2.2.0 are produced before the pin edit.
- [ ] The `browser-actions/setup-chrome` use resolves to v2.2.0 full SHA.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 2.5

**Effort**: S

**Verify**: `grep -Rn 'browser-actions/setup-chrome@' .github/workflows && cargo test --locked --workspace`

#### Task 3.5: Upgrade windows-sys/windows-link to 0.101.0

**Description**: W4 major: update `windows-sys` 0.61.2 and its `windows-link` 0.2.1 dependency to 0.101.0 in the Windows-only crates, closing `F-DEP-006` and `F-DEP-007`. Migration guide not retrieved — spike required: inspect upstream 0.101 changelog and Windows API changes before editing.

**Closes**: `F-DEP-006`, `F-DEP-007`

**Acceptance Criteria**:
- [ ] Migration notes covering windows-sys/windows-link 0.61/0.2→0.101 are produced, and the Windows code compiles/checks on a Windows runner.
- [ ] `Cargo.lock` resolves `windows-sys` and `windows-link` to 0.101.0; Windows CI jobs pass.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 2.5

**Effort**: M

**Verify**: `grep -A1 -E '^name = "(windows-sys|windows-link)"' Cargo.lock && cargo check --locked --all-targets && cargo test --locked --workspace`

#### Task 3.6: Replace serde_yaml and remove unsafe-libyaml

**Description**: W4 major: replace deprecated `serde_yaml` 0.9.34 with a maintained parser (`serde_yaml_ng` or `serde_norway`) in `flow.rs`/`workspace.rs`, remove `unsafe-libyaml` and the RUSTSEC-2024-0449 ignore, and replace the dangling `Task 5.3` comment in `ci.yml:66`, closing `F-DEP-004`, `F-DEP-005` and `F-DOCS-005`. Migration guide not retrieved — spike required: evaluate API/behavior differences and record a migration note before changing code.

**Closes**: `F-DEP-004`, `F-DEP-005`, `F-DOCS-005`

**Acceptance Criteria**:
- [ ] Migration notes comparing `serde_yaml_ng`/`serde_norway` APIs and YAML behavior are produced, followed by the parser swap with existing flow/workspace tests passing.
- [ ] `Cargo.lock` no longer contains the package names `serde_yaml` 0.9.34 or `unsafe-libyaml`; `.github/workflows/ci.yml` no longer ignores RUSTSEC-2024-0449 and `cargo audit --deny warnings` passes.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 2.5

**Effort**: M

**Verify**: `cargo audit --deny warnings && ! grep -Eq '^name = "(serde_yaml|unsafe-libyaml)"' Cargo.lock && cargo test --locked --workspace`

#### Task 3.7: Upgrade rquickjs family to 0.15.0

**Description**: W4 major, largest blast: upgrade `rquickjs`, `rquickjs-core` and `rquickjs-sys` from 0.9.0 to 0.15.0 across `js.rs`/`classic.rs`/feature configuration, closing `F-DEP-001`, `F-DEP-002`, `F-DEP-003`. Migration guide not retrieved — spike required: review upstream 0.9→0.15 release notes/CHANGELOG and produce migration notes first.

**Closes**: `F-DEP-001`, `F-DEP-002`, `F-DEP-003`

**Acceptance Criteria**:
- [ ] Migration notes for rquickjs 0.9→0.15 APIs are produced before code changes; all flow/JavaScript tests pass after the upgrade.
- [ ] `Cargo.lock` resolves `rquickjs`, `rquickjs-core` and `rquickjs-sys` to 0.15.0; release size budget test remains green.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 2.5

**Effort**: M

**Verify**: `grep -A1 -E '^name = "rquickjs(-core|-sys)?"' Cargo.lock && cargo test --locked --workspace`

#### Task 3.8: Verify M2 modernization gate

**Description**: Milestone-enabling M2: confirm all W4 major tasks 3.1–3.7 are closed or explicitly deferred, formatting/clippy/tests are green, and remaining duplicate dependencies match the Deferred table.

**Closes**: — (milestone-enabling: M2)

**Acceptance Criteria**:
- [ ] All W4 major tasks are closed; `cargo fmt --all --check` and clippy exit 0 and the suite passes at baseline-green.
- [ ] `cargo tree -d` duplicates are limited to the documented Deferred items (or have been removed).
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7

**Effort**: S

**Verify**: `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo tree -d && cargo test --locked --workspace`

## Phase P3

**Goal:** make tests honest and deterministic, reach 95.0% line coverage, then clean and refactor with tests first · **Milestone M3: CI line coverage ≥ 95.0% with floor 95.0, all dead-code/clean findings closed, and baseline-green holds.**

### Sprint 4 — Honest tests and coverage to target

#### Task 4.1: Make device/browser test skips explicit

**Description**: Close `F-TEST-001`: replace silent env-guard returns in device test suites with explicit skip accounting (e.g. a skipped counter/report or dedicated CI jobs) so a missing `MINIESTRO_DEVICE`/`MINIESTRO_WEB` is visible without inflating the passed count as full coverage.

**Closes**: `F-TEST-001`

**Acceptance Criteria**:
- [ ] Running the suite without device/browser env prints or records an explicit skipped count for the guarded tests instead of silently treating them as fully executed.
- [ ] Guarded suites with env available still execute and report normally; no test is silently skipped without appearing in the skip report.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 4.2: Add Android host-logic tests for hardware backend

**Description**: Part 1 of 2 for L-effort finding `F-TEST-002`: use the planned `/test-coverage` skill on `crates/miniestro/src/android_device.rs` to add stand-in/FakeDevice tests for `set_orientation`, `open_notifications`, `start_recording`/`stop_recording` retry/error branches.

**Closes**: `F-TEST-002`

**Acceptance Criteria**:
- [ ] `/test-coverage` is run for `android_device.rs`; new tests cover orientation, notification-shade retry, recording start/stop error paths without requiring a device.
- [ ] The new tests execute in the default workspace run (not silently skipped) and `cargo llvm-cov --workspace --summary-only` reports line coverage of `android_device.rs` above the baseline 63.74%.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: M

**Verify**: run `/test-coverage` on crates/miniestro/src/android_device.rs, then `cargo test --locked --workspace`

#### Task 4.3: Add iOS/device-helper host-logic tests

**Description**: Part 2 of 2 for L-effort finding `F-TEST-002`: add host-only tests for `device.rs` helpers (e.g. `await_keyboard_reading`) and iOS host paths around `ios.rs:2082` using fake devices, completing the split required by the finding effort.

**Closes**: `F-TEST-002`

**Acceptance Criteria**:
- [ ] New non-skipped tests exercise the keyboard-polling helper and corresponding iOS host paths with fake/stand-in devices.
- [ ] Device-free test suite covers the retry/error branches and the coverage delta is recorded.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 4.4: Replace wall-clock test assertions with deterministic state tests

**Description**: Close `F-TEST-006`: remove tight wall-clock assertions (`runner.rs:2025,2082`, `miniestro-bench/tests/schedule.rs:876-880`, `miniestro-bench/tests/timing.rs:215`) by injecting a clock/scheduler or asserting recorded durations/state transitions.

**Closes**: `F-TEST-006`

**Acceptance Criteria**:
- [ ] The listed tests no longer depend on tight real-time sleeps/bounds; they assert injected elapsed time or recorded step durations/state transitions.
- [ ] The suite passes repeatedly under concurrent/loaded execution without flaky timing failures.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 4.5: Add CLI and bench entry-point integration tests

**Description**: Close `F-TEST-004`: cover `miniestro-bench` `ab`/`merge`/`readme`/`report` dispatch and error paths plus `crates/miniestro/src/main.rs` startup/usage paths, extracting testable library functions where needed.

**Closes**: `F-TEST-004`

**Acceptance Criteria**:
- [ ] Integration tests invoke each bench subcommand and at least one usage/error path per subcommand.
- [ ] `cargo llvm-cov --workspace --summary-only` reports line coverage of `crates/miniestro/src/main.rs` above the baseline 40.27% and of `crates/miniestro-bench/src/main.rs` above its baseline after the added tests; no new test requires real devices.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 4.6: Resolve ignored tests and gate Safari coverage

**Description**: Close `F-TEST-005` (turn `agent_memory` into a bounded assertion or move it to bench tooling; track the keyboard-hide known gap explicitly) and `F-TEST-007` (add a macOS Safari smoke CI job or deterministic mocked Safari host tests counted in coverage).

**Closes**: `F-TEST-005`, `F-TEST-007`

**Acceptance Criteria**:
- [ ] Neither ignored test hides an unasserted probe or untracked known product gap; the keyboard gap has an explicit tracked test/issue reference.
- [ ] Safari host logic is exercised by a gating test path (macOS CI smoke job or deterministic mocked unit tests) and appears in coverage.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: M

**Verify**: `cargo test --locked --workspace && gh run list --workflow=web.yml --branch main --limit 1 --json conclusion,url`

#### Task 4.7: Replace implementation-coupled assertions with behavior assertions

**Description**: Close `F-TEST-008`: rewrite exact sequence/field/script-text assertions in `ios_host.rs:567-572`, `device_web.rs:1164,1180` and `android_unit.rs:213-221` to assert observable outcomes and invariants.

**Closes**: `F-TEST-008`

**Acceptance Criteria**:
- [ ] The cited tests assert observable outcomes, bounded request counts or required command semantics rather than exact internal ordering/field names/script text.
- [ ] All rewritten tests pass and still fail when the corresponding observable behavior is broken.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: S

**Verify**: `cargo test --locked --workspace`

#### Task 4.8: Raise coverage-floor ratchet to 89.5

**Description**: Close `F-TEST-003`: set `.github/coverage-floor` to 89.5 (89.526% rounded down) and add a documented CI check that fails when the floor-rounded measured coverage exceeds the checked-in floor.

**Closes**: `F-TEST-003`

**Acceptance Criteria**:
- [ ] `.github/coverage-floor` contains `89.5` (or the current floor raised per the documented rounding rule) and CI still enforces it.
- [ ] A CI step or documented check detects when measured coverage implies a higher floor than the checked-in value.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 3.8

**Effort**: S

**Verify**: `cat .github/coverage-floor && grep -n 'coverage-floor' .github/workflows/coverage.yml && cargo test --locked --workspace`

#### Task 4.9: Reach 95.0% line coverage and raise the floor

**Description**: Add targeted tests (including the coverage added in 4.1–4.8) until the CI-measured full-suite line coverage reaches the documented repository target of 95.0% lines, then raise `.github/coverage-floor` to `95.0`.

**Closes**: — (milestone-enabling: M3)

**Acceptance Criteria**:
- [ ] The CI coverage run reports `Line coverage: ≥95.0%` with `.github/coverage-floor` equal to `95.0`.
- [ ] Targeted tests are non-skipped in the coverage environment and close the device-free/host coverage gaps named in `F-TEST-002` and `F-TEST-004` (android/ios host logic and CLI entry points), measured by the CI coverage report.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8

**Effort**: M

**Verify**: `gh run view --workflow=coverage.yml --json conclusion,url` and confirm the step output shows `Line coverage: ≥95.0% (floor 95.0%, target 95%)`; `cat .github/coverage-floor`

### Sprint 5 — Cleanup, refactor and M3 gate

#### Task 5.1: Fix misplaced doc comment and name the repeated wait constant

**Description**: Close `F-CLEAN-002` by moving the `bar_cover` doc comment from `keyboard_key` to the intended helper, and `F-CLEAN-012` by replacing the repeated 300 ms literal with a named constant/helper.

**Closes**: `F-CLEAN-002`, `F-CLEAN-012`

**Acceptance Criteria**:
- [ ] The doc comment at `runner.rs:1532` is attached to the function it describes and `keyboard_key` has no unrelated doc comment.
- [ ] The repeated 300 ms wait uses a named constant/helper rather than magic literals.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: S

**Verify**: `cargo test --locked --workspace`

#### Task 5.2: Split runner exec and scroll_until_visible

**Description**: Close `F-CLEAN-001` and `F-CLEAN-015`: extract cohesive helpers from `runner.rs` `exec` (445 lines) and `scroll_until_visible` (265 lines) so each function is a readable orchestration layer.

**Closes**: `F-CLEAN-001`, `F-CLEAN-015`

**Acceptance Criteria**:
- [ ] `exec` and `scroll_until_visible` delegate to extracted helpers and each top-level function is under 100 lines (counted by line inspection).
- [ ] Runner behavior tests from the P3 test tasks pass unchanged.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: M

**Verify**: `cargo test --locked --workspace && cargo clippy --locked --workspace --all-targets -- -D warnings`

#### Task 5.3: Split web swipe/on_event and replace boolean flag parameters

**Description**: Close `F-CLEAN-003`, `F-CLEAN-004` and `F-CLEAN-014`: extract `WebDevice::swipe` and `on_event` branches into focused helpers and replace positional boolean flag parameters with named options/config enums.

**Closes**: `F-CLEAN-003`, `F-CLEAN-004`, `F-CLEAN-014`

**Acceptance Criteria**:
- [ ] `swipe` and `on_event` are under 100 lines each after extracting event/gesture helpers.
- [ ] No changed public/private helper uses bare positional boolean flags; call sites use named options or explicit enums.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 5.4: Extract WebDevice transport/events module (part 1)

**Description**: Part 1 of 2 for L-effort finding `F-CLEAN-005`: extract CDP transport/event handling out of the ~2,300-line `WebDevice` in `web.rs` into a focused module with characterization tests preserved.

**Closes**: `F-CLEAN-005`

**Acceptance Criteria**:
- [ ] Web transport/event logic lives in a separate module/type and `WebDevice` no longer owns that code inline.
- [ ] All existing web host tests pass against the extracted module.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 5.5: Extract WebDevice browser/input module (part 2)

**Description**: Part 2 of 2 for L-effort finding `F-CLEAN-005`: extract browser lifecycle and input/selector operations from `WebDevice` into focused collaborators, completing the split of the god class.

**Closes**: `F-CLEAN-005`

**Acceptance Criteria**:
- [ ] Browser lifecycle/input operations live in separate focused collaborators and `web.rs` `WebDevice` is reduced to a coordinator.
- [ ] Web-related tests and clippy pass after the second extraction.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9, 5.4

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 5.6: Refactor flow command parser and run_on_device parameters

**Description**: Close `F-CLEAN-006` by splitting `flow.rs` `command()` into per-command-family parsing helpers and `F-CLEAN-007` by introducing a run-options struct for `main.rs` `run_on_device` and removing the `too_many_arguments` allowance.

**Closes**: `F-CLEAN-006`, `F-CLEAN-007`

**Acceptance Criteria**:
- [ ] `flow.rs` command parsing delegates to per-family helpers and the top-level `command()` match is ≤100 lines (measured by line count).
- [ ] `run_on_device` takes a request/options struct and no `#[allow(clippy::too_many_arguments)]` remains.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: M

**Verify**: `cargo test --locked --workspace && cargo clippy --locked --workspace --all-targets -- -D warnings`

#### Task 5.7: Refactor bench summary rendering and score computation

**Description**: Close `F-CLEAN-008` and `F-CLEAN-009`: extract section renderers from `miniestro-bench/src/summary.rs::render_fragment` and scoring stages from `scores.rs::compute_scores`.

**Closes**: `F-CLEAN-008`, `F-CLEAN-009`

**Acceptance Criteria**:
- [ ] `render_fragment` and `compute_scores` are split into focused helpers under 100 lines each.
- [ ] Bench library tests and report snapshots/output remain green.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 5.8: Refactor Swift Responder dispatch and hideKeyboard

**Description**: Close `F-CLEAN-010` and `F-CLEAN-011`: split `Responder.swift` dispatch and action handlers into focused types/extensions and reduce `hideKeyboard` to a short sequence of strategy helpers.

**Closes**: `F-CLEAN-010`, `F-CLEAN-011`

**Acceptance Criteria**:
- [ ] `Responder.swift` dispatch is separated from action handlers and `hideKeyboard` is under 100 lines after strategy extraction.
- [ ] The iOS host/agent test suite (or macOS xcodebuild gate) passes.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 5.9: Rename short serde Node fields with explicit wire names

**Description**: Close `F-CLEAN-013`: give the private serde `Node` struct in `screen.rs` clear field names while preserving the protocol wire names with explicit serde renames.

**Closes**: `F-CLEAN-013`

**Acceptance Criteria**:
- [ ] `screen.rs` `Node` fields have descriptive names and explicit serde renames preserve the existing wire protocol.
- [ ] Screen/agent protocol tests pass unchanged.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9

**Effort**: S

**Verify**: `cargo test --locked --workspace`

#### Task 5.10: Clean dead code and verify M3 gate

**Description**: Close `F-DEAD-001`..`F-DEAD-003`: remove or wire the unused `LONG_CLICKABLE`, the unread `headless`/`flatten_debug_output` fields, and the orphaned `bench/web/phone.mjs` / `bench/ci/peak-procs.sh`. Delegate final dead-code/cleanliness review to the user via `code-review mode cleanup` and `code-review mode clean` when those modes are available in the user's skill set; the audit does not run them. Verify milestone M3: CI line coverage ≥95.0% with `.github/coverage-floor` = 95.0, and Tasks 5.1–5.9 (CLEAN findings) plus `F-DEAD-001`..`F-DEAD-003` have their acceptance criteria satisfied.

**Closes**: `F-DEAD-001`, `F-DEAD-002`, `F-DEAD-003` (also milestone-enabling: M3)

**Acceptance Criteria**:
- [ ] The dead constant/fields/orphan files are removed or wired with tests; grep confirms no remaining unused `LONG_CLICKABLE` host constant, unread `headless`/`flatten_debug_output` fields, or unreferenced `bench/web/phone.mjs`/`bench/ci/peak-procs.sh`.
- [ ] M3 gate passes: CI line coverage ≥95.0%, `.github/coverage-floor` is 95.0, and all DEAD and CLEAN findings closed by P3 (Tasks 5.1–5.10) have their listed acceptance criteria satisfied.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 4.9, 5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7, 5.8, 5.9

**Effort**: M

**Verify**: manual user-side `code-review mode cleanup` and `code-review mode clean` (when available in the user's skill set) or the grep/test checks above; then `cat .github/coverage-floor && cargo test --locked --workspace`

## Phase P4

**Goal:** close UX, performance and documentation findings · **Milestone M4: UX findings closed, documentation matches code, all P4 tasks complete and baseline-green holds; no numeric perf budget clause is bound because PERF findings cite no measured baseline metric (perf work is verified structurally by Task 6.3–6.5).**

### Sprint 6 — Polish UX, performance and docs

#### Task 6.1: Make report flow/step status accessible

**Description**: Close `F-UX-001`: add accessible textual status labels for flows and steps instead of `aria-hidden="true"` glyphs and colour-only status in `report.rs`.

**Closes**: `F-UX-001`

**Acceptance Criteria**:
- [ ] Generated report HTML exposes each flow/step pass/fail state to assistive technology with visible/accessible status text, not only colour or `aria-hidden` glyphs.
- [ ] A report rendering test or HTML assertion covers the accessible status markup.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 5.10

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 6.2: Keep report file/tag info visible on mobile

**Description**: Close `F-UX-002`: change the under-640px CSS in `report.rs` so `.file` and `.tags` are not hidden with `display:none`, preserving file/tag information on small screens.

**Closes**: `F-UX-002`

**Acceptance Criteria**:
- [ ] The mobile media query no longer uses `display:none` for `.file`/`.tags`; information remains reachable/wrapped.
- [ ] Report HTML/CSS test asserts the mobile rule retains file and tag content.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 5.10

**Effort**: S

**Verify**: `cargo test --locked --workspace`

#### Task 6.3: Optimize Android agent hot paths

**Description**: Close `F-PERF-001`..`F-PERF-004`: avoid per-node hint/error string work and `getBytes` allocations in `Tree.java`, cache/reuse `Idle.java` signature/maps, and remove the discarded JSON dump/re-parse in `Channel.java::tapIf`.

**Closes**: `F-PERF-001`, `F-PERF-002`, `F-PERF-003`, `F-PERF-004`

**Acceptance Criteria**:
- [ ] The four Android agent hot paths no longer perform the cited per-node/per-poll allocations or discarded JSON dump; agent tests pass.
- [ ] A profiler/benchmark note or code-level counter confirms the removed allocation/recompute sites.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 5.10

**Effort**: M

**Verify**: `cargo test --locked --workspace`

#### Task 6.4: Optimize selector cache eviction and iframe updates

**Description**: Close `F-PERF-005` and `F-PERF-006`: replace clear-all cache eviction in `select.rs` with bounded eviction and update iframe node buffers in place in `web.rs`.

**Closes**: `F-PERF-005`, `F-PERF-006`

**Acceptance Criteria**:
- [ ] The selector cache evicts only old entries instead of clearing everything at the threshold.
- [ ] Iframe handling test asserts the node list is updated in place without cloning the full cross-origin node array on each update; selector/web tests pass.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 5.10

**Effort**: S

**Verify**: `cargo test --locked --workspace`

#### Task 6.5: Optimize runner/device polling, cloning and set allocation

**Description**: Close `F-PERF-007`..`F-PERF-009`: replace the 2 ms `run_shell` poll with backoff/blocking wait, clone requests lazily only on retry, and borrow strings in the wheel `HashSet`.

**Closes**: `F-PERF-007`, `F-PERF-008`, `F-PERF-009`

**Acceptance Criteria**:
- [ ] The three cited hot paths no longer use the tight 2 ms poll, eager request clone or per-call string-clone set.
- [ ] Runner/device tests pass and timeout/retry behavior is unchanged.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 5.10

**Effort**: S

**Verify**: `cargo test --locked --workspace`

#### Task 6.6: Align documentation claims via doc-manager

**Description**: Close `F-DOCS-001`, `F-DOCS-003`, `F-DOCS-004`, `F-DOCS-006`, `F-DOCS-007`, `F-DOCS-008`, `F-DOCS-010`, `F-DOCS-011`, `F-DOCS-012` and `F-DOCS-015` using the planned `/doc-manager` skill: fix the Indonesian Rust badge, version/tag references and install snippets, CLAUDE coverage note, benchmark feature count, clap backlog item, size baseline table, build env vars, `skills --dir` docs, CI workflow table, and iOS field wording.

**Closes**: `F-DOCS-001`, `F-DOCS-003`, `F-DOCS-004`, `F-DOCS-006`, `F-DOCS-007`, `F-DOCS-008`, `F-DOCS-010`, `F-DOCS-011`, `F-DOCS-012`, `F-DOCS-015`

**Acceptance Criteria**:
- [ ] Each listed documentation claim matches the code/manifests: `rust-2024` badge, consistent installed tag/version and CLAUDE note, accurate feature count derived from `bench/features.json`, obsolete clap item marked/removed, current size table, both env-var alternatives, `skills --dir`, full CI table, and corrected iOS field statement.
- [ ] `/doc-manager` validation or link/grep checks confirm no stale references remain; the docs tests (if any) pass.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 5.10

**Effort**: M

**Verify**: run `/doc-manager` on README.md, README.id.md, CLAUDE.md, docs/benchmark.md, docs/benchmark.id.md, docs/perf-backlog.md, docs/cpu-mem-backlog.md, then `cargo test --locked --workspace`

#### Task 6.7: Verify M4 polish gate

**Description**: Milestone-enabling M4: confirm UX findings `F-UX-001`/`F-UX-002` are closed, documentation matches code, all P4 tasks are complete, and baseline-green holds; no numeric perf budget is asserted because PERF findings have no measured baseline metric.

**Closes**: — (milestone-enabling: M4)

**Acceptance Criteria**:
- [ ] UX findings are closed with tests/assertions and documentation checks pass; all P4 tasks are complete.
- [ ] Baseline-green holds and the final workspace validation commands exit 0.
- [ ] `cargo test --locked --workspace` passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored (baseline-green holds)

**Dependencies**: 6.1, 6.2, 6.3, 6.4, 6.5, 6.6

**Effort**: S

**Verify**: `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace`

## Dependency table

| Task | Depends on | Blocks | Wave |
|---|---|---|---:|
| Pre.1 | — | Pre.2, Pre.3 | 1 |
| Pre.2 | Pre.1 | 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 | 2 |
| Pre.3 | Pre.1 | 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 | 2 |
| 0.1 | Pre.2, Pre.3 | 0.8 | 3 |
| 0.2 | Pre.2, Pre.3 | 0.8 | 3 |
| 0.3 | Pre.2, Pre.3 | 0.8 | 3 |
| 0.4 | Pre.2, Pre.3 | 0.8 | 3 |
| 0.5 | Pre.2, Pre.3 | 0.8 | 3 |
| 0.6 | Pre.2, Pre.3 | 0.8 | 3 |
| 0.7 | Pre.2, Pre.3 | 0.8 | 3 |
| 0.8 | 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 | 1.1, 1.2, 1.3, 1.4, 1.5, 2.1, 2.2, 2.3, 2.4 | 4 |
| 1.1 | 0.8 | 2.5 | 5 |
| 1.2 | 0.8 | 2.5 | 5 |
| 1.3 | 0.8 | 2.5 | 5 |
| 1.4 | 0.8 | 2.5 | 5 |
| 1.5 | 0.8 | 2.5 | 5 |
| 2.1 | 0.8 | 2.5 | 5 |
| 2.2 | 0.8 | 2.5 | 5 |
| 2.3 | 0.8 | 2.5 | 5 |
| 2.4 | 0.8 | 2.5 | 5 |
| 2.5 | 1.1, 1.2, 1.3, 1.4, 1.5, 2.1, 2.2, 2.3, 2.4 | 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7 | 6 |
| 3.1 | 2.5 | 3.8 | 7 |
| 3.2 | 2.5 | 3.8 | 7 |
| 3.3 | 2.5 | 3.8 | 7 |
| 3.4 | 2.5 | 3.8 | 7 |
| 3.5 | 2.5 | 3.8 | 7 |
| 3.6 | 2.5 | 3.8 | 7 |
| 3.7 | 2.5 | 3.8 | 7 |
| 3.8 | 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7 | 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8 | 8 |
| 4.1 | 3.8 | 4.9 | 9 |
| 4.2 | 3.8 | 4.9 | 9 |
| 4.3 | 3.8 | 4.9 | 9 |
| 4.4 | 3.8 | 4.9 | 9 |
| 4.5 | 3.8 | 4.9 | 9 |
| 4.6 | 3.8 | 4.9 | 9 |
| 4.7 | 3.8 | 4.9 | 9 |
| 4.8 | 3.8 | 4.9 | 9 |
| 4.9 | 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8 | 5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7, 5.8, 5.9, 5.10 | 10 |
| 5.1 | 4.9 | 5.10 | 11 |
| 5.2 | 4.9 | 5.10 | 11 |
| 5.3 | 4.9 | 5.10 | 11 |
| 5.4 | 4.9 | 5.5, 5.10 | 11 |
| 5.5 | 4.9, 5.4 | 5.10 | 12 |
| 5.6 | 4.9 | 5.10 | 11 |
| 5.7 | 4.9 | 5.10 | 11 |
| 5.8 | 4.9 | 5.10 | 11 |
| 5.9 | 4.9 | 5.10 | 11 |
| 5.10 | 4.9, 5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7, 5.8, 5.9 | 6.1, 6.2, 6.3, 6.4, 6.5, 6.6 | 13 |
| 6.1 | 5.10 | 6.7 | 14 |
| 6.2 | 5.10 | 6.7 | 14 |
| 6.3 | 5.10 | 6.7 | 14 |
| 6.4 | 5.10 | 6.7 | 14 |
| 6.5 | 5.10 | 6.7 | 14 |
| 6.6 | 5.10 | 6.7 | 14 |
| 6.7 | 6.1, 6.2, 6.3, 6.4, 6.5, 6.6 | — | 15 |

## Execution waves

Tasks with no unmet dependencies, grouped by the round they can start in. Everything in a wave can run in parallel.

| Wave | Tasks |
|---:|---|
| 1 | Pre.1 |
| 2 | Pre.2, Pre.3 |
| 3 | 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 |
| 4 | 0.8 |
| 5 | 1.1, 1.2, 1.3, 1.4, 1.5, 2.1, 2.2, 2.3, 2.4 |
| 6 | 2.5 |
| 7 | 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7 |
| 8 | 3.8 |
| 9 | 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8 |
| 10 | 4.9 |
| 11 | 5.1, 5.2, 5.3, 5.4, 5.6, 5.7, 5.8, 5.9 |
| 12 | 5.5 |
| 13 | 5.10 |
| 14 | 6.1, 6.2, 6.3, 6.4, 6.5, 6.6 |
| 15 | 6.7 |

## Milestones

| ID | Phase | Exit condition (measurable) | Verify with |
|---|---|---|---|
| ME | Pre | `CLAUDE.md` updated via `/agent-config update`, `AGENTS.md` created via `/agent-config create`; Pre.1 notes record build/test commands and environment | `test -f CLAUDE.md && test -f AGENTS.md && test -s docs/agent-environment.md` |
| M0 | P0 | Clean checkout builds and suite passes at ≥ 1445 passed / 0 failed / ≤ 2 ignored; fmt/clippy pass; latest main `ci`, `ios`, `web`, `coverage` runs green | `cargo build --locked && cargo fmt --all --check && cargo test --locked --workspace` and `gh run list --branch main --limit 10 --json workflowName,conclusion,url` |
| M1 | P1 | `cargo audit --json` has zero vulnerabilities; no remaining direct patch/minor updates; all High SEC/BUG tasks closed | `cargo audit --json | jq '.vulnerabilities.list | length'` and `cargo test --locked --workspace` |
| M2 | P2 | Every W4 major current (or deferred with rationale); duplicates match Deferred; fmt/clippy/tests green | `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo tree -d && cargo test --locked --workspace` |
| M3 | P3 | CI line coverage ≥ 95.0% lines and `.github/coverage-floor` = 95.0; all DEAD and CLEAN findings closed by P3 have their listed acceptance criteria satisfied; baseline-green holds | Coverage workflow log shows `Line coverage: ≥95.0% (floor 95.0%, target 95%)`; `cat .github/coverage-floor`; `cargo test --locked --workspace` |
| M4 | P4 | UX findings closed; docs match code; all P4 tasks complete; baseline-green holds (no numeric perf budget bound) | `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace` |

## Deferred and out of scope

| ID | Severity | Why deferred | Revisit when |
|---|---|---|---|
| F-DEP-008 | Medium | Dev-only transitive via `codspeed-divan-compat-walltime`; last release 2023-08-20 and latest remains 1.3.0, so no compatible version exists without replacing the benchmark harness. | CodSpeed/divan publishes a drop-in release without `condtype`. |
| F-DEP-009 | Medium | Dev-only transitive via `statrs`/`approx`/`codspeed`; latest remains 0.2.19 (2024-05-03). | Upstream publishes a newer release or CodSpeed updates its dependency ranges. |
| F-DEP-010 | Medium | Dev-only transitive via `png` 0.18.1; latest remains 0.3.7 (2024-12-06). | `png` 0.18.x changes its deflate dependency or moves to a newer release. |
| F-DEP-011 | Medium | Transitive dev dependency pinned by `codspeed`/`statrs` (installed 0.5.1, latest 0.7.0). | `codspeed`/`statrs` permits approx 0.6/0.7. |
| F-DEP-012 | Medium | Transitive via `fancy-regex` 0.21 (installed 0.8.0, latest 0.11.1); cannot bump independently. | `fancy-regex` releases with newer bit-set support. |
| F-DEP-013 | Medium | Transitive via `bit-set` (installed 0.8.0, latest 0.10.2). | `bit-set` is updated by its parent. |
| F-DEP-014 | Medium | Dev proc-macro transitive via CodSpeed (installed 0.14.0, latest 0.16.0). | `codspeed-divan-compat-macros` updates itertools. |
| F-DEP-015 | Medium | Dev transitive via `codspeed` 6.1 (installed 0.18.0, latest 0.19.1). | `codspeed` releases a compatible statrs 0.19 update. |
| F-DEP-022 | Low | Duplicate `miniz_oxide` 0.8.9/0.9.1 is pinned by separate parent ranges; no direct dependency to update. | Parent crates update ranges or after Task 2.4/3.6 dependency refresh. |
| F-DEP-023 | Low | Duplicate `syn` 2.0.119/3.0.10 comes from separate proc-macro dependencies; no direct control. | Proc-macro dependencies update to syn 3 after refreshes. |

## Risks

| Risk | Affects | Mitigation |
|---|---|---|
| Coverage target 95.0% depends on full CI suite including Chrome/Firefox and device-free host tests; local workspace coverage is 83.93% | Tasks 4.1–4.9, 5.10 | Measure with CI coverage workflow; add non-skipped host tests first and raise the floor only after CI reports ≥95.0% |
| Major upgrades (rquickjs, serde_yaml replacement, windows-sys) may break APIs or YAML/JS behavior | Tasks 3.5–3.7 | Each major starts with a migration spike/notes AC from upstream release notes; keep behavior tests and release size budget green |
| iOS/macOS checks (Xcode regeneration, Safari smoke, Swift refactor) cannot run on Linux | Tasks 0.3, 4.6, 5.8 | Run on macOS CI runner and require recorded CI run evidence before marking tasks done |
| `F-CI-006` macOS/safari cancellations may be runner infrastructure rather than workflow config | Task 0.7 | Record root cause/run link; if infrastructure persists, capture the failure with a concrete mitigation and do not mark M0 until web run is green |
| Explicit skip accounting could alter pass/ignore counts | Task 4.1 | Report skips separately without reducing the recorded 1445 passed count or adding ignored tests; baseline-green AC enforces the recorded bar |
| Refactors could regress behavior without coverage | Tasks 5.1–5.9 | Every refactor depends on Task 4.9 (tests/coverage tasks) and keeps the full suite green |
| Documentation alignment changes install tags while no git tag/release exists yet | Task 6.6 | Align docs to the release process and record the published tag; do not print a tag that does not exist |

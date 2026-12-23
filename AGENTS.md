# miniestro

Drive Android emulators, real phones, iOS simulators, desktop browsers and local apksim instances from one CLI, one MCP server and one flow file.

## Commands

- Build: `cargo build -p miniestro`
- Test: `cargo test --workspace`
- Format check: `cargo fmt --all --check`
- Lint: `cargo clippy --workspace --all-targets`
- Web device tests: `MINIESTRO_WEB=1 cargo test -p miniestro --test device_web -- --test-threads=1`
- Coverage: `cargo llvm-cov --workspace`, plus `MINIESTRO_WEB=1 cargo llvm-cov -p miniestro --test device_web`
- Release build: `cargo build --release -p miniestro --target <triple>`. The Android agent jar is built once on Linux by a plain `cargo build -p miniestro` and every target embeds it; see `.github/workflows/release.yml`.

## Tests

- Every change is test-first, red then green: a test that fails for the right reason, then the code that makes it pass.
- A change must cover 95% of the lines it adds or changes. The `coverage` workflow checks that with diff-cover on every pull request.
- Line coverage must never fall below `.github/coverage-floor`. A change that raises coverage raises the floor to the new figure, rounded down to one decimal, in the same pull request. Never lower it.
- Coverage counts the workspace tests and the real-Chrome web tests. Android and iOS device tests need a device, so they are not counted; code that only runs on a device still needs unit tests for the parts that run without one.

## Releases

- Every release build raises the patch version by one first. `cargo` rewrites `Cargo.lock` itself. `--version` and the MCP `serverInfo` read the version from `Cargo.toml`; nothing else restates it.
- A local release build leaves the README `V=<tag>` install snippets alone. Those name a tagged, published release and follow the tag, not the version.

## Communication

- Write every reply to the operator in Bahasa Indonesia, even when the operator writes in English. That covers answers, status lines, summaries, questions and plan lists.
- Keep code, identifiers, comments, commit messages, pull request bodies and repository documentation in English. `README.id.md` mirrors `README.md`; change the pair together.
- Keep a technical term in English where the Indonesian word would be ambiguous, for example `flow`, `shard`, `commit`, `release`, `coverage`.

## Environment

- Measured on 2026-12-15: `cargo +stable llvm-cov --workspace` alone reports 83.3% of lines against a floor of 89.0, because the web run is the difference. Measure the web suite before calling a local figure a regression.
- `ANDROID_HOME` or `ANDROID_SDK_ROOT` points at the SDK. `MINIESTRO_DEVICE`, `MINIESTRO_WEB`, `MINIESTRO_CHROME` and `MINIESTRO_AGENT_JAR` select a device, the web suite, a browser binary, and the agent jar. `MINIESTRO_REQUIRE_DEVICE` makes a run fail, rather than skip, when the device or browser it should have used is missing.

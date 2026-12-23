# miniestro

[English](README.md) | [Bahasa Indonesia](README.id.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2024-orange.svg?logo=rust)](https://www.rust-lang.org)

A Maestro-compatible end-to-end test runner for Android, iOS and the web, in one Rust binary.

Point it at the flows you already have. miniestro runs Maestro YAML unchanged, so a suite written
for Maestro runs here with no rewrite, on a device, a simulator, or a browser.

- **One binary, nothing to install beside it.** The Android agent is compiled into it and pushed
to the device at run time. No JVM, no Node, no Gradle plugin, no change to the app under test.
- **It waits for the app to settle, not for a timer.** A step ends when accessibility events go
quiet and the main thread and the tree are stable, so a slow device does not fail a suite and a
fast one does not wait for nothing.
- **It reads the accessibility tree, not screenshots.** Selectors match what a screen reader
sees. On iOS, when the tree has nothing, miniestro falls back to reading the text drawn on screen,
and finds a lone symbol, such as an arrow inside a merged label, where it is drawn.

```yaml
appId: com.example.app
---
- launchApp
- tapOn: "Sign in"
- inputText: "user@example.com"
- tapOn: "Continue"
- assertVisible: "Welcome"
```

```sh
miniestro test flows/                              # a folder, as `maestro test` takes it
miniestro test login.yaml -e PASSWORD=secret --format junit --output report.xml
miniestro --device emulator-5554,emulator-5556 test flows/ --shard-split 2
miniestro lint flows/                              # check flows without a device
miniestro hierarchy                                # what is on screen now
miniestro --platform web test web-flows/           # headless Chrome (`url:` in the flow)
miniestro --platform ios test flows/               # an iOS simulator, on a Mac
miniestro --device apksim:7400 test flows/         # a local apksim instance, one app
```

## Why miniestro?

One word is enough to explain what this tool does:

- **A compatible Maestro replacement.** Flows already written for Maestro run unchanged. The
  `-estro` part echoes Maestro, so a team immediately understands that this tool reads the same
  format.
- **A lighter version.** The `mini` part describes the main advantage: one small binary with no
  JVM, low memory use, and fast startup. Fits developer laptops and CI alike.
- **No confusion on one machine.** The binary is named `miniestro`, so it can sit alongside the
  real Maestro without clashing, and is easy to tell apart in scripts and pipelines.
- **Clearly an internal project.** The name "Maestro" is not used verbatim, so it does not read as
  an official mobile.dev product.

miniestro is an internal project and is not affiliated with Maestro or mobile.dev. "Maestro" is
used here only to refer to flow format compatibility.

## What it supports

The Maestro flow format: taps, text, swipes, scrolling, assertions, app control, links, keys,
clipboard, screenshots and visual assertions, recordings, location, orientation, permissions,
media, dark mode, `runFlow`, `repeat`, `retry`, scripts. Plus the maestro-runner extensions
`wait`, `runShell`, `dragAndDrop`, `openNotifications`, `acceptAlert`, `dismissAlert`, and
maestro-runner's `else`.

Selectors: text and id regexes with the full syntax, index, states, relative positions,
hierarchy, size, traits. `${...}` JavaScript expressions run on QuickJS with `http` (multipart
forms too), `faker` and `require()`. `config.yaml` supports globs, tags and execution order.
Reports: JUnit, HTML, JSON, Allure. Also videos, variables masked in reports, sharding across
devices, and a restart of the device agent if it dies mid-run.

| Platform | How it is driven |
|---|---|
| Android | Devices and emulators, through a Java agent on the device (no Gradle, no app install) |
| iOS | Simulators, through an XCUITest bundle built on first use. Needs a Mac with Xcode |
| Web | Chrome over the DevTools Protocol, headless unless `--headed`. Firefox over WebDriver BiDi |
| apksim | A local apksim instance (`apksim --control 7400 app.apk`): one app, driven over its loopback TCP control channel. `--device apksim:PORT` or `MINIESTRO_DEVICE=apksim:PORT` |

On iOS a simulator has no airplane mode, no Back key, no volume keys, and cannot set the camera
or notification permissions: those are the app's to ask for, as in Maestro. On the web a flow
names its page with `url:` where a phone flow has `appId:`; `--emulate pixel-7` gives the page a
phone's size, touch and user agent.

An apksim instance is one app already running its APK: taps, swipes, keys, text, the accessibility
screen tree, screenshots, permissions and `appearance` go over its control channel; the app the
instance serves is the only one `launchApp` can restart, and clearing app data is `ctl.py erase`
out of band.

## Commands

| Command | What it does |
|---|---|
| `miniestro test <paths>` | Run flows from files or folders |
| `miniestro lint <paths>` | Parse and check flows without a device |
| `miniestro devices` | List connected devices |
| `miniestro hierarchy` | Print the accessibility tree of what is on screen |
| `miniestro screenshot [path]` | Save what is on screen |
| `miniestro doctor` | Check the toolchain: adb, JDK, SDK, emulators, Chrome |
| `miniestro latency` | Measure agent round trips |
| `miniestro skills [--print]` | Install the AI skill file (`SKILL.md`) for agents |
| `miniestro mcp` | Serve the MCP interface |
| `miniestro session start/log/save/clear/stop/serve` | Drive an app one command at a time, then save what worked as a flow |
| `miniestro look`, `miniestro do` | Read the screen, run ad-hoc commands in a live session |

Global flags go before or after the command: `--device`, `--platform`,
`--auto-start-emulator`, `--start-emulator`, `--headed`, `--emulate`.
`miniestro test` also takes `-e/--env`, `--env-file`, `--include-tags`, `--exclude-tags`,
`--format`, `--output`, `--config`, `--retries`, `--shard-split`, `--shard-all`, `--app-file`,
`--video`, `--continuous`, `--find-timeout`, `--slow-mo`, `--debug-output`,
`--update-screenshots`, `--failed`.

`--failed` reruns only the flows that failed in the last run, recorded in
`~/.miniestro/last-failed.json`, so a fix is checked against what actually broke.

`--slow-mo MS` waits that long before each command, for watching a run or pacing a slow
device. `slowMo: MS` in `config.yaml` does the same. The default of 0 leaves the pace to the app.

## Repository layout

| Path | What lives there |
|---|---|
| `crates/miniestro` | The runner and the CLI: flow parsing, selector matching, the `Device` trait and its back ends, JavaScript, reports, session, MCP |
| `crates/miniestro-bench` | The benchmark harness: runs the same flows with each tool and renders the medal report |
| `crates/miniestro-hotpaths` | Host-side micro-benchmarks (divan, under CodSpeed) |
| `agent/android` | The Java device agent, compiled by `build.rs` with `javac` + `d8` and embedded in the binary |
| `agent/ios` | The XCUITest agent and a fixture app, generated from `project.yml` with XcodeGen |
| `bench` | Flow corpora (`flows`, `flows-ios`, `tam-flows`, `web-flows`), `features.json`, and the CI shell scripts |
| `docs` | The benchmark methodology and the performance backlogs |

The Android agent runs as the shell user through `app_process`, reads every window's
accessibility tree through a hidden `UiAutomation`, injects input straight into the input
manager, and decides the UI has settled from accessibility events going quiet, a main-thread
idle probe, and a stable-tree check. The host talks to it over one TCP connection through
`adb forward`, in length-prefixed JSON, after a per-run token. The web has no agent: miniestro drives
Chrome over CDP on its own WebSocket client.

## Building

Rust, a JDK (17+) and the Android SDK (`ANDROID_HOME`, with a platform and build-tools):

```sh
cargo build --release          # target/release/miniestro, agent included
```

Without a JDK or SDK the binary builds with no agent and refuses Android devices.
`MINIESTRO_AGENT_JAR=<path>` embeds an agent built elsewhere, for cross builds.

For iOS nothing extra at build time. On a Mac with Xcode the first `--platform ios` run builds
the agent for the simulator (about a minute) into `~/Library/Caches/miniestro` and keeps it until
the agent changes. `MINIESTRO_IOS_AGENT=<path>` uses one built elsewhere.

## Tests

```sh
cargo test --workspace                                              # no device needed
MINIESTRO_DEVICE=emulator-5554 cargo test -p miniestro -- --test-threads=1   # also on a device
MINIESTRO_WEB=1 cargo test -p miniestro --test device_web                   # real headless Chrome
```

Most tests need no device: the runner runs against a scripted `FakeDevice`
(`crates/miniestro/src/testing.rs`), the parser and selectors against literals. Tests that need a
device or emulator pass trivially unless `MINIESTRO_DEVICE` names one. The iOS device tests need a
booted simulator with the fixture app installed. `MINIESTRO_DEBUG=1` traces every agent call with
its time.

Every change is test first: a failing test, then the code that makes it pass. Line coverage
must stay above the floor in `.github/coverage-floor`, and the lines a pull request adds must be
at least 95% covered.

## CI

| Workflow | Runs on | What it does |
|---|---|---|
| `ci.yml` | push, pull request | `cargo test --workspace` and clippy, on Ubuntu |
| `coverage.yml` | push, pull request | `cargo llvm-cov` with the coverage floor, then the web and Firefox tests |
| `web.yml` | push, pull request | Web tests on a real Chrome (the runner's, or Chrome for Testing with its headless shell) on Linux, Windows and macOS, plus a Firefox job |
| `ios.yml` | push, manual | iOS simulator tests on a macOS runner |
| `firefox-android.yml` | pull request | The Firefox-on-Android path |
| `release.yml` | version tag, manual | Release binaries for macOS, Windows and Linux (see below) |

The benchmark workflows (`android-bench.yml`, `android-bench-windows.yml`, `ios-bench.yml`,
`web-bench.yml`, `web-android-bench.yml`) run only on `workflow_dispatch`, so they cost nothing
until someone starts one. They need KVM emulators, macOS runners and third-party benchmark apps.
See `docs/benchmark.md`.

## Benchmark

<!-- benchmark-web:start -->
Each of the 42 performance events is a medal event. A performance metric is an event of its own on each platform and host (Web (desktop, Chrome, Linux runner)), so a tool that wins on one and not another shows it. Written by `miniestro-bench readme`, from GitHub Actions runs.

**Performance**

| Tool | 🥇 | 🥈 | 🥉 | Total |
|---|---:|---:|---:|---:|
| [miniestro](https://github.com/panicDev/miniestro) | 41 | 1 | 0 | 42 |
| [maestro](https://github.com/mobile-dev-inc/maestro) | 1 | 26 | 0 | 27 |

### Web (desktop, Chrome, Linux runner)

![Web (desktop, Chrome, Linux runner)](docs/bench/web-desktop-chrome-linux-runner.svg)

Chrome for Testing 159.0.8154.59, headless, 1280 x 800; GitHub Linux runner.

| Tool | 🥇 | 🥈 | 🥉 | Total |
|---|---:|---:|---:|---:|
| [miniestro](https://github.com/panicDev/miniestro) | 41 | 1 | 0 | 42 |
| [maestro](https://github.com/mobile-dev-inc/maestro) | 1 | 26 | 0 | 27 |

![Web (desktop, Chrome, Linux runner): every scenario](docs/bench/web-desktop-chrome-linux-runner-scenarios.svg)

<details><summary>Every metric's scores</summary>

| Metric | miniestro | maestro |
|---|---:|---:|
| Install size | **3.1 MB** | 396.3 MB |
| CLI start (--version) | **1 ms** | 1304 ms |
| Peak host memory | **227.5 MB** | 301.3 MB |
| Host CPU time, whole suite | **23.94 s** | 703.73 s |
| Runs passed | **100%** | 59% |
| Run-to-run variation | 2.4% (SD 12 ms) | **0.8%** (SD 114 ms) |
| aria_hidden_flow | **0.38 s** | 10.93 s |
| async_states | **2.39 s** | — |
| cart_totals | **0.43 s** | 12.31 s |
| checkout_review | **0.40 s** | 10.28 s |
| context_menu_trap | **0.45 s** | 18.54 s |
| control_inventory | **0.95 s** | — |
| date_picker | **0.41 s** | 19.92 s |
| debounced_search | **1.63 s** | 13.27 s |
| deferred_dialog | **1.31 s** | — |
| div_soup | **0.44 s** | 20.83 s |
| filter_deep_link | **0.42 s** | 9.66 s |
| gift_card_purchase | **0.38 s** | — |
| iframe_form | **0.41 s** | — |
| infinite_scroll | **2.47 s** | — |
| kanban_board | **0.72 s** | 12.72 s |
| login_form | **0.47 s** | 19.29 s |
| lying_labels | **0.45 s** | 13.70 s |
| native_dialogs | **0.40 s** | — |
| new_tab_flow | **0.43 s** | — |
| newsletter_signup | **0.44 s** | 15.58 s |
| onboarding_wizard | **1.08 s** | — |
| order_history | **0.42 s** | 13.40 s |
| otp_auto_advance | **0.72 s** | — |
| overlay_trap | **0.84 s** | 12.07 s |
| playbook_cleanup | **0.44 s** | 18.48 s |
| price_sorting | **0.37 s** | 8.97 s |
| product_reviews | **0.38 s** | 8.94 s |
| promo_storefront | **1.59 s** | 17.77 s |
| saved_addresses | **0.42 s** | 11.60 s |
| shadow_dom_form | **0.39 s** | — |
| stale_dom | **0.39 s** | — |
| sticky_chrome | **0.42 s** | — |
| virtualized_table | **1.58 s** | — |
| wishlist | **0.44 s** | 16.28 s |
| Whole app suite (sum) | **24.88 s** | — |
| App flows passed | **100%** | 59% |

</details>
<!-- benchmark-web:end -->

<!-- benchmark-android:start -->
Each of the 62 performance events is a medal event. A performance metric is an event of its own on each platform and host (Android (emulator, KVM, Linux runner)), so a tool that wins on one and not another shows it. Written by `miniestro-bench readme`, from GitHub Actions runs.

**Performance**

| Tool | 🥇 | 🥈 | 🥉 | Total |
|---|---:|---:|---:|---:|
| [miniestro](https://github.com/panicDev/miniestro) | 59 | 0 | 1 | 60 |
| [speedrun](https://github.com/hubastard/speedrun) | 2 | 56 | 0 | 58 |
| [maestro](https://github.com/mobile-dev-inc/maestro) | 2 | 0 | 48 | 50 |

### Android (emulator, KVM, Linux runner)

![Android (emulator, KVM, Linux runner)](docs/bench/android-emulator-kvm-linux-runner.svg)

emulator-5554: sdk_gphone64_x86_64 Android 16 (API 36), x86_64 emulator, software GPU (SwiftShader); GitHub ubuntu-latest runner (4 vCPU, 16 GB), Android emulator on KVM.

| Tool | 🥇 | 🥈 | 🥉 | Total |
|---|---:|---:|---:|---:|
| [miniestro](https://github.com/panicDev/miniestro) | 59 | 0 | 1 | 60 |
| [speedrun](https://github.com/hubastard/speedrun) | 2 | 56 | 0 | 58 |
| [maestro](https://github.com/mobile-dev-inc/maestro) | 2 | 0 | 48 | 50 |

![Android (emulator, KVM, Linux runner): every scenario](docs/bench/android-emulator-kvm-linux-runner-scenarios.svg)

<details><summary>Every metric's scores</summary>

| Metric | speedrun | miniestro | maestro |
|---|---:|---:|---:|
| Install size | 3.7 MB | **2.6 MB** | 396.3 MB |
| CLI start (--version) | 1 ms | **1 ms** | 1332 ms |
| Invalid flow reported | 2 ms | **1 ms** | 2311 ms |
| One-command flow (connect + run) | 1.14 s | **0.53 s** | 13.62 s |
| App launch | 2.01 s | **1.67 s** | 16.54 s |
| Navigation | — | — | — |
| Scroll to element | 3.99 s | **3.48 s** | 27.32 s |
| Text input | 6.49 s | **4.86 s** | 42.85 s |
| Assertion burst | 2.47 s | **1.70 s** | 18.71 s |
| Repeated taps | 7.58 s | **7.22 s** | 47.86 s |
| Whole suite (sum of medians) | — | — | — |
| Peak host memory | 5.4 MB | **2.0 MB** | 661.5 MB |
| Host CPU time, whole suite | 1.65 s | **0.04 s** | 122.79 s |
| Peak device agent memory | 147.7 MB | **133.3 MB** | 160.3 MB |
| Runs passed | **83%** | **83%** | **83%** |
| Run-to-run variation | 4.0% (SD 169 ms) | 4.1% (SD 137 ms) | **2.6%** (SD 771 ms) |
| app/animations | 67.88 s | **31.28 s** | 803.58 s |
| app/appearance | 12.53 s | **10.39 s** | 227.94 s |
| app/cart | 20.13 s | **14.84 s** | — |
| app/chat | 20.08 s | **18.47 s** | 168.26 s |
| app/deep_links | 26.28 s | **24.56 s** | 97.62 s |
| app/device | 33.20 s | **28.20 s** | 277.45 s |
| app/drag | 20.41 s | **16.39 s** | — |
| app/feed | 35.28 s | **20.81 s** | — |
| app/gestures | 9.10 s | **7.61 s** | 133.31 s |
| app/inputs | — | **36.54 s** | — |
| app/native | 17.83 s | **17.02 s** | — |
| app/onboarding | 7.96 s | **6.74 s** | — |
| app/popups | 32.70 s | **29.80 s** | 187.93 s |
| app/profile | 31.48 s | **30.28 s** | 360.43 s |
| app/remember_me | 13.04 s | **11.42 s** | 186.60 s |
| app/scripting | 14.58 s | **12.47 s** | 132.45 s |
| app/selectors | 26.54 s | **17.62 s** | 202.38 s |
| app/shop_checkout | 69.16 s | **65.44 s** | — |
| app/sign_in | 12.88 s | **11.83 s** | 204.08 s |
| app/timing | 16.93 s | **15.72 s** | 205.13 s |
| app/Whole app suite (sum) | — | **427.42 s** | — |
| app/App flows passed | 93% | **98%** | 65% |
| tam/async_states | 16.31 s | **15.39 s** | 31.05 s |
| tam/bottom_tabs | 2.91 s | **2.79 s** | 20.91 s |
| tam/broken_accessibility | 3.35 s | **3.10 s** | 23.33 s |
| tam/choice_controls | 4.45 s | **3.99 s** | 34.29 s |
| tam/control_inventory | 11.30 s | **9.15 s** | 54.00 s |
| tam/debounced_search | 6.64 s | **5.87 s** | 35.67 s |
| tam/error_recovery | 7.05 s | **6.13 s** | 32.00 s |
| tam/flattened_login | 8.21 s | **6.71 s** | 37.61 s |
| tam/flattened_registration_form | 5.85 s | **5.52 s** | 34.85 s |
| tam/gestures | 4.75 s | **3.98 s** | 25.88 s |
| tam/huge_virtualized_list | 17.65 s | **11.74 s** | 196.42 s |
| tam/infinite_scroll_list | 8.55 s | **7.05 s** | 55.99 s |
| tam/login_form | 7.67 s | **6.85 s** | 42.42 s |
| tam/modal_flow | 3.90 s | **3.50 s** | 25.93 s |
| tam/permission_prompt | 10.83 s | **10.51 s** | 32.71 s |
| tam/photo_picker | 4.37 s | **3.53 s** | 23.11 s |
| tam/product_catalog | 3.34 s | **3.01 s** | 28.01 s |
| tam/sequential_onboarding | 7.83 s | **6.01 s** | 47.54 s |
| tam/sticky_chrome_target | 4.66 s | **3.36 s** | — |
| tam/text_input_variations | 7.51 s | **6.78 s** | 44.97 s |
| tam/vision_only | 3.12 s | **2.78 s** | 22.40 s |
| tam/webview_accessibility | 8.17 s | **7.06 s** | 36.57 s |
| tam/Whole app suite (sum) | 158.42 s | **134.83 s** | — |
| tam/App flows passed | **100%** | **100%** | 97% |

</details>
<!-- benchmark-android:end -->

Both fields above are one run each, three recorded runs per tool and scenario, from
`web-bench.yml` on a GitHub Linux runner (Chrome for Testing 159.0.8154.59, headless, 1280 x 800)
and `android-bench.yml` on the same kind of runner (Android 16 emulator on KVM, software GPU).
The iOS field is in the same harness and runs the same way; see `docs/benchmark.md`.

## Installing a release

Binaries for macOS, Windows and Linux are on the
[releases page](https://github.com/panicDev/miniestro/releases), each with the Android agent built in.
There is nothing to install beside them: no JVM, no Node, no Gradle plugin. The snippets below name the latest release, `v0.1.3`.

| Platform | Asset |
|---|---|
| Linux, x86_64 | `miniestro-x86_64-unknown-linux-musl` (static, no glibc needed) |
| macOS, Apple silicon | `miniestro-aarch64-apple-darwin` |
| macOS, Intel | `miniestro-x86_64-apple-darwin` |
| Windows, x86_64 | `miniestro-x86_64-pc-windows-msvc.exe` |

### Linux

```sh
V=v0.1.3
curl -fsSL -o miniestro "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-x86_64-unknown-linux-musl"
chmod +x miniestro
sudo install -m 755 miniestro /usr/local/bin/miniestro
miniestro --version
```

It is a static binary, so any distribution works with no extra packages. To drive Android you
need `adb` and an emulator or a phone:

```sh
# Debian and Ubuntu
sudo apt install android-tools-adb
# Fedora
sudo dnf install android-tools
# Arch
sudo pacman -S android-tools
```

The full SDK is what gives you `emulator` and an AVD; Android Studio installs it, or the command
line tools do. With it, set `ANDROID_HOME` and miniestro uses that `adb` and `emulator`:

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
miniestro doctor
```

The web needs Chrome (or Firefox) on `PATH`, or `MINIESTRO_CHROME` pointing at it.

### macOS

The binary is not signed, so Gatekeeper stops the first run ("cannot be opened because the
developer cannot be verified"). Clearing the quarantine flag on the download is the same thing
System Settings' "Open Anyway" does, and it is done here before the file is installed:

```sh
V=v0.1.3
# Apple silicon
curl -fsSL -o miniestro "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-aarch64-apple-darwin"
# Intel
# curl -fsSL -o miniestro "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-x86_64-apple-darwin"

chmod +x miniestro
xattr -d com.apple.quarantine miniestro 2>/dev/null   # nothing to clear when it came from a browser
sudo install -m 755 miniestro /usr/local/bin/miniestro
miniestro --version
```

Android on macOS: `brew install --cask android-commandlinetools`, then
`sdkmanager --install "platform-tools" "emulator"` and set `ANDROID_HOME`.

iOS simulators need Xcode and its command line tools (`xcode-select --install`). The first
`--platform ios` run builds the XCUITest agent for the simulator, about a minute, into
`~/Library/Caches/miniestro`:

```sh
miniestro --platform ios doctor
```

The web needs Chrome, which macOS has at `/Applications/Google Chrome.app`.

### Windows

Download `miniestro-x86_64-pc-windows-msvc.exe` from the
[releases page](https://github.com/panicDev/miniestro/releases), rename it to `miniestro.exe`, and put it
somewhere on `PATH`:

```powershell
$V = "v0.1.3"
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\miniestro" | Out-Null
Invoke-WebRequest -Uri "https://github.com/panicDev/miniestro/releases/download/$V/miniestro-x86_64-pc-windows-msvc.exe" -OutFile "$env:LOCALAPPDATA\miniestro\miniestro.exe"
$env:PATH = "$env:LOCALAPPDATA\miniestro;$env:PATH"   # add it to PATH for good in System Properties
miniestro --version
```

SmartScreen may warn on the first run (unsigned binary): "More info", then "Run anyway".

Android on Windows: install Android Studio, or the command line tools, then set `ANDROID_HOME`
and add `platform-tools` and `emulator` to `PATH`. `miniestro doctor` says which of adb, a device and
curl it cannot find.

### Any platform

`miniestro doctor` checks what the platform needs, and `miniestro doctor --platform web` or
`--platform ios` checks those instead. It exits 0 only when everything it looks for is there.

The agent jar is attached to each release too, for a build somewhere else:
`MINIESTRO_AGENT_JAR=<path> cargo build`.

`.github/workflows/release.yml` builds all five on a version tag (`v*`) and publishes them as a
release; run by hand, it leaves them as that run's artifacts. The agent is built once, on Linux,
and every target embeds that same jar: `--version` names it, and two different agents push over
each other on a device.

## Documentation

| Document | Contents | Bahasa Indonesia |
|---|---|---|
| [docs/benchmark.md](docs/benchmark.md) | Metrics, fields, scenarios, and how to run the benchmark | [benchmark.id.md](docs/benchmark.id.md) |
| [docs/perf-backlog.md](docs/perf-backlog.md) | Where a run's time goes, and the ranked perf work | [perf-backlog.id.md](docs/perf-backlog.id.md) |
| [docs/cpu-mem-backlog.md](docs/cpu-mem-backlog.md) | Host CPU and memory backlogs | [cpu-mem-backlog.id.md](docs/cpu-mem-backlog.id.md) |
| [docs/install-size-backlog.md](docs/install-size-backlog.md) | Binary size budget and the work that shrank it | [install-size-backlog.id.md](docs/install-size-backlog.id.md) |

## License

MIT, see [LICENSE](LICENSE).

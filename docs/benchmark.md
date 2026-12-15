# The benchmark

[English](benchmark.md) | [Bahasa Indonesia](benchmark.id.md)

`miniestro-bench` compares miniestro, speedrun and Maestro on the same scenarios and the same
device, and awards medals: gold, silver and bronze per metric, Olympic style. Results within
2% of each other tie (both get the higher medal; the next rank is skipped). A tool with no
value for a metric — it does not support it, or failed more than half its runs — gets no
medal for it.

The harness is `crates/miniestro-bench`. Its flows live in `bench/`, and one run ends in a JSON
results file that `miniestro-bench report` turns into a self-contained HTML page.

## Contents

- [Metrics](#metrics)
- [Scenarios](#scenarios)
- [Fairness](#fairness)
- [On GitHub Actions, per platform](#on-github-actions-per-platform)
- [Results](#results)
- [Where each tool runs on the reference machine](#where-each-tool-runs-on-the-reference-machine-windows-11)
- [Running it](#running-it)

## Metrics

| Group | Metric | Better | What it measures |
|---|---|---|---|
| Start-up | Install size | lower | Bytes on disk needed to drive Android: the binary, plus Maestro's `lib` folder (not the Java runtime it needs). |
| Start-up | CLI start | lower | Median wall time of `--version` (10 runs): how heavy the binary is to start. |
| Start-up | Invalid flow reported | lower | Wall time to reject a flow with an unknown command. A tool that exits 0 on it gets no value: CI would call the run green. |
| Start-up | One-command flow | lower | Wall time of a flow with one `pressKey: Home`: agent start, connection, one command, teardown. |
| Execution | App launch, Navigation, Scroll to element, Text input, Assertion burst, Repeated taps | lower | Median wall time of the tool's passing runs of each scenario, start of the command to its exit. |
| Execution | Whole suite | lower | Sum of the scenario medians (only for a tool with a value for each). |
| Resources | Peak host memory | lower | Median of the per-run peak memory of the tool's main process. |
| Resources | Host CPU time | lower | Sum over scenarios of the median CPU time (user + kernel) of the tool and every process it starts. On Linux the harness is a child subreaper, so a process the tool orphans is counted too, in CPU time and, when it is the largest, in peak memory; one still running 5 s after the tool exits is stopped. macOS has no subreaper: an orphan there is not counted. |
| Resources | Peak device agent memory | lower | Median of the per-run highest resident memory of the tool's processes on the device, sampled every 0.5 s. |
| Reliability | Runs passed | higher | Share of all device runs that passed. |
| Reliability | Run-to-run variation | lower | Mean coefficient of variation of wall time over the scenarios where every tool in the field has three or more passing runs, so every tool is averaged over the same scenarios (no row when there is none). The report shows each tool's mean standard deviation in ms over the same scenarios beside it (`4.0% (SD 15 ms)`): a reading aid, not a medal event. |
| Speedrun Bench app | One per flow, Whole app suite, App flows passed | lower (passed: higher) | Wall time of each flow of speedrun's own benchmark app (see below), their sum (only for a tool that passed every flow), and the share of flow runs passed. |
| Tester Army mobile benchmark | One per flow, Whole app suite, App flows passed | lower (passed: higher) | The same, for Tester Army's mobile benchmark app (see below). |
| Features | One per feature in `bench/features.json` where the tools differ | higher | Features every tool supports the same way award no medal. Full support beats partial; no support wins nothing. Each category also shows a score (supported 1, partial ½) and its medal count. |

## Scenarios

`bench/flows/*.yaml`, the same file for every tool, against Android's Settings app (on every
emulator image, so anyone can rerun this):

- `launch` — a cold start, then one assertion.
- `navigate` — three screens one level down and back.
- `scroll` — `scrollUntilVisible` to the bottom of the list, into a screen, then back to the top.
- `input` — type into the search field, erase, type again, hide the keyboard.
- `assertions` — fifteen checks of one screen, with regex, id and relative selectors.
- `taps` — in and out of one screen five times with `repeat`.
- `trivial` — one command: start-up overhead.
- `invalid` — an unknown command: error detection.

### Speedrun Bench app

`--scenarios app` runs every flow of speedrun's own benchmark app
([`bench/app`](https://github.com/hubastard/speedrun/tree/main/bench/app)) as `app/<flow>`: a
React Native app built to be hard to test (screens that never stop moving, popups, lists that
load as they scroll, a custom keypad, a Jetpack Compose screen). Its flows are Maestro flows, so
every tool runs them. Set up:

```sh
git -C ../speedrun checkout v0.2.11      # the checkout next to this repository
gh release download bench-app -R hubastard/speedrun -p 'speedrun-bench-<hash>.apk'
adb install -r speedrun-bench-<hash>.apk # <hash>: `bench/app/bench.sh hash` in that checkout
```

`MINIESTRO_BENCH_APP_FLOWS` points at another flows folder. Maestro takes about 45 minutes for
the suite (over 20 of them on the flow with screens that never stop moving), so run the app
with one iteration: `--scenarios app --iterations 1`.

### Tester Army mobile benchmark

`--scenarios tam` runs `bench/tam-flows` as `tam/<flow>`: the scenarios of Tester Army's mobile
benchmark (`apps/mobile-benchmark` in [tester-army/e2e](https://github.com/tester-army/e2e)), an
Expo app of surfaces that are hard to automate (merged and hidden accessibility trees, native
alerts over modals, a keyboard over the submit button, virtualized lists, a WebView, system
permission dialogs). Every tool runs it. The Apple Pay scenarios (iOS only) and the Stripe one (card
details in a live payment sheet) are not run. Taps by position are at whole percentages of the
screen, as Maestro and speedrun take no decimals.

## Fairness

- Before every run the device is reset to the same state: every known tool's test agent
  stopped, whichever tools the run covers (an agent left by an earlier run holds the UiAutomation
  connection and blocks the others), adb forwards removed, Settings' data cleared
  (Android otherwise reopens Settings on the last screen visited), animations back to their
  defaults (miniestro and speedrun turn them off; Maestro does not), portrait, light mode, home
  screen.
- Each tool runs each scenario once unrecorded first (agent install, file caches), then the
  recorded runs. On Android the tools take turns within each iteration so drift spreads across
  them. On iOS each tool runs its warm-up and recorded runs as one block, after every tool's
  agent is stopped (see *Agents between runs* below).
- A tool is never measured on its own against others measured together: a rerun covers every
  tool, so all of them see the same device state (Android's Apps screen lists recently opened
  apps only once some app has been opened) and the same timing.
- Every tool drives the same emulator through the same adb server.
- Results accumulate across benchmark runs (`--merge-into`). speedrun and Maestro keep every
  batch recorded at their current version and are scored on their best: per scenario,
  the batch with the fastest median, and the lowest memory and CPU medians of any batch. miniestro
  is scored on its latest batch only, so a miniestro regression shows straight away. A new version
  of a competitor discards its earlier batches.

## On GitHub Actions, per platform

Results come from these workflows, each run by hand (`workflow_dispatch`), so anyone can rerun
them on the same machines:

| Workflow | Field | Device | Tools |
|---|---|---|---|
| `android-bench.yml` | Android (Linux runner) | Android 16 emulator on KVM, `ubuntu-latest` | all three, natively |
| `android-bench-windows.yml` | Android (Windows runner) | Android 16 emulator on WHPX, `windows-latest` | miniestro (its native Windows build; its Linux build also runs, in WSL, a supplement that is not scored) and Maestro natively, speedrun in WSL |
| `ios-bench.yml` | iOS (macOS runner) | iPhone simulator (newest iOS on the image), `macos-15` | all three, each in a block of its own |

Each workflow runs one job per group of scenarios (the Settings scenarios together, then each
app flow alone, or two or three short ones together), every job on its own freshly booted device
with every tool taking turns on it, so a comparison never spans two machines. The longest jobs
start first, by each group's minutes in the last full run (`bench/ci/minutes-*.txt`), and a
failed miniestro run's debug folder is kept with the job's outputs, for a week. On iOS, a failed
run is followed by a reboot of the simulator and an unrecorded warm-up of the tool, so nothing
it left (a system prompt) reaches the next run, whichever tool's it is. A final job merges the
jobs' results (`miniestro-bench merge`) and renders the report. `miniestro-bench readme --field
"<name>=<results.json>"...` then writes the medal tables and a chart per field into
`docs/bench/`.

**Each field scores separately.** A performance metric is a medal event of its own in each
field (Android on a Linux runner, Android on a Windows runner, iOS on a Mac), so a tool that
wins on one platform and not another shows it. The 56 feature events count once. The charts
show each tool's time against miniestro's: the geometric mean, over the scenarios both passed,
of the tool's time over miniestro's.

What a field leaves out, and why (the report says so under each field, from the run's
`MINIESTRO_BENCH_NOT_MEASURED`):

- **speedrun on Windows runners.** speedrun is POSIX-only, so on Windows it runs in WSL. WSL 1's
  kernel cannot run it ("Flow directories do not contain any Flow files", even for a flow in
  WSL's own filesystem); WSL 2 can, but its mirrored networking is not available on these
  runners (`ConfigureNetworking 0x803b0015`), and without it WSL 2 cannot reach the ports the
  Windows adb server forwards to each tool's on-device agent.
- **The iOS Settings scenarios** are their own flows (`bench/flows-ios`), against iOS's
  Settings app; iOS has no Back key, so they go back with the swipe in from the screen's left
  edge, which every tool can make. The simulator has no VoiceOver, so Accessibility is checked
  by what it does show.
- **Agents between runs.** The Android reset stops every tool's on-device agent before each run.
  On iOS a tool's agent is an XCTest runner, kept up between runs (speedrun's and miniestro's
  are; starting one through xcodebuild takes most of half a minute), and an idle runner slows
  whichever tool runs next (miniestro's navigation took 27.6 s with speedrun's runner up beside
  it, 21.1 s without). So on iOS each tool runs as a block: every `xcodebuild
  test-without-building` host is stopped first (a host relaunches a stopped runner), then every
  runner on the simulator, then the tool's warm-up starts its own agent and its recorded runs
  follow. The iOS reset between runs clears the apps' state and leaves the running tool's agent
  up, as its user would see on their second test.

The CI emulators draw in software (SwiftShader), so their times are slower than a desktop
with a GPU, and runners are shared machines: absolute times vary from run to run, the
rankings much less.

## Results

Both fields that have been run here are below: the web desktop field and the Android field, each
on a GitHub Linux runner, on 2026-12-11, from `web-bench.yml` (`systems=linux`, `fields=desktop`,
`iterations=3`, [run 48706323125](https://github.com/panicDev/miniestro/actions/runs/48706323125)) and
`android-bench.yml` (`iterations=3`, [run 48713174351](https://github.com/panicDev/miniestro/actions/runs/48713174351)).
Each artifact is that run's JSON and HTML report (`web-report-desktop-linux`, `android-report`);
the tables and charts are the README's [Benchmark](../README.md#benchmark) section and
`docs/bench/`.

### Web desktop

| Metric | miniestro | Maestro |
|---|---:|---:|
| Install size | 3.1 MB | 396.3 MB |
| CLI start (`--version`) | 1 ms | 1,304 ms |
| Peak host memory | 227.5 MB | 301.3 MB |
| Host CPU time, whole suite | 23.94 s | 703.73 s |
| Flows passed | 100% (34 of 34) | 59% (20 of 34) |
| Median time per flow, the 20 both passed | 0.44 s | 13.33 s |

Maestro took the one event miniestro did not, run-to-run variation (0.8% against 2.4%): its runs
are long enough that a fixed cost like a page load moves its median little. On the 20 flows both
tools passed, Maestro was 26.8 times slower (geometric mean of the per-flow ratios).

Maestro's web mode is beta, and 14 of the 34 flows failed on it, so it gets no medal for those
scenarios and the suite sums leave them out:

| Reason | Flows |
|---|---|
| Element not found (a selector the flow uses works in miniestro) | `async_states`, `iframe_form`, `new_tab_flow`, `otp_auto_advance`, `shadow_dom_form`, `stale_dom`, `gift_card_purchase` |
| `scrollUntilVisible` did not reach the element | `control_inventory`, `infinite_scroll`, `sticky_chrome`, `virtualized_table` |
| No double tap, and no native dialog handling, in its web mode | `deferred_dialog`, `native_dialogs` |
| No key press (`Press Tab key`) | `onboarding_wizard` |

speedrun is not in a web field: it drives Android and iOS only.

### Android

All three tools ran, on one emulator: Android 16 (API 36), x86_64, software GPU.

| Metric | miniestro | speedrun | Maestro |
|---|---:|---:|---:|
| Install size | **2.6 MB** | 3.7 MB | 396.3 MB |
| CLI start (`--version`) | **1 ms** | 1 ms | 1,332 ms |
| Invalid flow reported | **1 ms** | 2 ms | 2,311 ms |
| One-command flow (connect and run) | **0.53 s** | 1.14 s | 13.62 s |
| App launch | **1.67 s** | 2.01 s | 16.54 s |
| Scroll to element | **3.48 s** | 3.99 s | 27.32 s |
| Text input | **4.86 s** | 6.49 s | 42.85 s |
| Assertion burst | **1.70 s** | 2.47 s | 18.71 s |
| Repeated taps | **7.22 s** | 7.58 s | 47.86 s |
| Peak host memory | **2.0 MB** | 5.4 MB | 661.5 MB |
| Host CPU time, whole suite | **0.04 s** | 1.65 s | 122.79 s |
| Peak device agent memory | **133.3 MB** | 147.7 MB | 160.3 MB |
| Runs passed | **98%** (156/160) | 96% (153/160) | 84% (134/160) |
| Run-to-run variation | 4.1% (SD 137 ms) | 4.0% (SD 169 ms) | **2.6%** (SD 771 ms) |
| App flows passed (speedrun's app) | **98%** | 93% | 65% |
| Tester Army flows passed | **100%** | **100%** | 97% |

miniestro took 59 of the 62 golds, speedrun 2 and Maestro 2 (CLI start ties: both 1 ms, so both
take gold). speedrun's 56 silvers are the sub-second gaps: it is close to miniestro on every metric,
and on the app and Tester Army flows the two are within about a second of each other per flow.

Two rows read `—` for every tool. `navigate` fails 3 of 3 runs for all three, so it scores
nothing: Android 16's Settings no longer shows "Recently opened apps", which the flow asserts
(on miniestro, `Element not found: "Recently opened apps"`, after the tap into Apps succeeded). The
"Whole suite" sums leave a failed scenario out for the tool that failed it, so they too go empty.
The `Runs passed` row counts the eight Settings scenarios only (24 runs per tool), which is where
all three land on 87.5%: the same `navigate` failure, and nothing else. Counting every app and
Tester Army flow, miniestro passed 156 of 160 runs, speedrun 153, Maestro 134. miniestro's only flow that
never passed is `app/onboarding`; speedrun's are `app/inputs` and `app/profile`; Maestro's are
`app/cart`, `app/drag`, `app/feed`, `app/inputs`, `app/native`, `app/onboarding`,
`app/shop_checkout` and `tam/sticky_chrome_target`.

The Windows field (`android-bench-windows.yml`) and the iOS one (`ios-bench.yml`) have not been
run here. They need WHPX or macOS runners and take hours. Run them the same way and the same
commands write their tables.

## Where each tool runs on the reference machine (Windows 11)

speedrun is macOS/Linux only, so it runs in WSL 2. miniestro's Linux build runs there too, so
the two compare like for like (same OS, same measurement: GNU time inside Linux, which leaves
out wsl.exe's start-up). Maestro and miniestro run natively on Windows. Native runs are measured
through the Windows process handle (peak working set) and a job object (CPU time of the whole
process tree). The report adds miniestro's native Windows build against Maestro as a supplement,
outside the medal tables.

## Running it

Prerequisites on the reference machine:
- an emulator (`emulator-5554`);
- a WSL distribution (`MiniestroUbuntu`) with GNU time, a Linux adb of the same version as
  Windows' (talking to the Windows server), and speedrun (v0.2.11) and a Linux miniestro build
  under `/opt/bench`;
- Maestro 2.12.1 unpacked into `bench/tools/maestro-2.12.1` (the `maestro.zip` of its
  `cli-2.12.1` release; `MAESTRO_HOME` points elsewhere) and a Java 17 runtime on `PATH`. The
  harness starts its JVM directly, as `maestro.bat` would, so the process measured is Maestro's;

Build the two miniestro binaries first, with `sh bench/build.sh`:
- It builds the native Windows release, which builds the agent.
- It copies that agent jar to `bench/tools/miniestro-agent.jar`.
- It builds the Linux release in WSL with the same jar into `/opt/bench/miniestro`. That build is
  statically linked against musl, non-PIE, and stripped of unwind tables and notes. It needs
  `musl-tools` and `lld` in the distribution (see `docs/install-size-backlog.md`).
- It checks the Linux binary against its size budget (`crates/miniestro/tests/size.rs`).
- Set `MINIESTRO_BENCH_WSL` when the distribution has another name.

```sh
sh bench/build.sh
target/release/miniestro-bench run --iterations 5 --out bench/results/results.json
target/release/miniestro-bench report bench/results/results.json --out report/index.html --no-readme
```

`--tools miniestro,speedrun` and `--scenarios navigate,scroll` narrow a run. `--version` is
measured on its own, so it is not a scenario.

`report` writes a self-contained HTML page, and by default also rewrites the results section of
`README.md`: the medal tables and every metric, winner in bold. That section sits between the
`<!-- benchmark:start -->` and `<!-- benchmark:end -->` markers when the file has them, otherwise
it goes in before the `## License` heading. `--readme <path>` points at another file.

The README's tables are written by `miniestro-bench readme` instead, which also draws a chart per
field into `docs/bench/`:

```sh
target/harness/miniestro-bench readme --field "Web (desktop, Chrome, Linux runner)=web-desktop-linux.json" \
  --charts docs/bench --readme README.md --section web
```

It rewrites only the `<!-- benchmark-<section>:start -->` and `<!-- benchmark-<section>:end -->`
block, so a field can be added without touching the others. `report`'s `--no-readme` keeps it out
of the README, which is what the workflows use: they publish the JSON and the HTML as artifacts.

Guards against measuring the wrong build:
- **Newest build:** `miniestro-windows` runs the most recently built `target/*/release/miniestro.exe`,
  or `MINIESTRO_WINDOWS_BIN` when that is set.
- **Same agent:** the run is refused when the miniestro builds name different agents in
  `--version`. Builds with different agents delete each other's agent jar on the device and
  push their own on every run.
- **No child processes:** each native run records how many processes it started. A miniestro
  run that started more than itself is flagged in the progress output.

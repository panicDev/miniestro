//! The tools the benchmark runs, and how each runs on this kind of host.

use crate::timing::Process;
use crate::schedule::{newest_build, Tool, DEVICE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where the benchmark runs.
#[derive(Debug, Clone)]
pub enum BenchHost {
    /// Windows, with the POSIX-only tools in this WSL distribution.
    WindowsWsl { distro: String },
    /// Linux or macOS: every tool natively.
    Unix,
}

/// Where each tool ran, for the results' notes.
pub fn where_tools_ran(host: &BenchHost, platform: Platform) -> String {
    match (host, platform) {
        (BenchHost::WindowsWsl { distro }, Platform::Android | Platform::Ios) => format!(
            "speedrun (which runs on macOS/Linux only) and miniestro's Linux build (a supplement, not scored) in WSL ({distro}); Maestro (Java 17) and miniestro natively on Windows. All drive the same emulator through the same Windows adb server."
        ),
        (BenchHost::Unix, Platform::Android) => "Every tool natively on the host, driving the same emulator through the same adb server.".into(),
        (BenchHost::Unix, Platform::Ios) => "Every tool natively on the Mac, driving the same simulator; each tool's runs in a block of their own, every other tool's test runner stopped first.".into(),
        (_, Platform::Web) => where_web_tools_ran(Browser::from_env()),
    }
}

/// The browser a web field drives: Chrome, unless MINIESTRO_BENCH_WEB_BROWSER names Firefox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Browser {
    Chrome,
    Firefox,
}

impl Browser {
    /// The browser called `name` (any case), if it is one a web field drives.
    pub fn named(name: &str) -> Option<Browser> {
        match name.to_ascii_lowercase().as_str() {
            "chrome" => Some(Browser::Chrome),
            "firefox" => Some(Browser::Firefox),
            _ => None,
        }
    }

    /// The browser a setting names, Chrome when it names none (or one there is no field for).
    pub fn parse(setting: Option<&str>) -> Browser {
        setting.and_then(Browser::named).unwrap_or(Browser::Chrome)
    }

    /// This run's: MINIESTRO_BENCH_WEB_BROWSER.
    pub fn from_env() -> Browser {
        Browser::parse(std::env::var("MINIESTRO_BENCH_WEB_BROWSER").ok().as_deref())
    }

    /// As a field's name has it: "Chrome", "Firefox".
    pub fn name(self) -> &'static str {
        match self {
            Browser::Chrome => "Chrome",
            Browser::Firefox => "Firefox",
        }
    }

    /// As settings and file names have it: "chrome", "firefox".
    pub fn id(self) -> &'static str {
        match self {
            Browser::Chrome => "chrome",
            Browser::Firefox => "firefox",
        }
    }
}

/// Where each tool ran in a web field, for the results' notes.
pub fn where_web_tools_ran(browser: Browser) -> String {
    match browser {
        Browser::Chrome => "Every tool natively on the host, each run driving a headless Chrome of its own (the same Chrome, in a 1280 x 800 window), against the same local server of the app.".into(),
        Browser::Firefox => "Every tool natively on the host, each run driving a headless Firefox of its own (the same pinned Firefox release, in a 1280 x 800 window), against the same local server of the app.".into(),
    }
}

/// A Windows runner's "where each tool ran" with miniestro's native build as the field's
/// miniestro and its Linux build (in WSL) as the supplement: what results recorded before it
/// said becomes what a run now says.
pub fn native_windows_placement(old: &str) -> String {
    old.replace("miniestro and speedrun (which runs on macOS/Linux only) in WSL", "speedrun (which runs on macOS/Linux only) and miniestro's Linux build (a supplement, not scored) in WSL")
        .replace("miniestro-windows natively on Windows as a supplement", "miniestro natively on Windows")
}

impl BenchHost {
    /// This machine: Windows with MINIESTRO_BENCH_WSL's distribution (default MiniestroUbuntu),
    /// else Unix.
    pub fn here() -> BenchHost {
        if cfg!(windows) {
            BenchHost::WindowsWsl {
                distro: env_or("MINIESTRO_BENCH_WSL", "MiniestroUbuntu"),
            }
        } else {
            BenchHost::Unix
        }
    }
}

/// The Maestro release every field runs (its latest, cli-2.12.1): unpacked into
/// bench/tools/maestro-<version> by the setup scripts.
pub const MAESTRO_VERSION: &str = "2.12.1";

pub fn env_or(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

pub fn tools(repo: &Path, host: &BenchHost) -> Vec<Tool> {
    // On Windows, speedrun (POSIX only) and miniestro's Linux build run in WSL, so they compare
    // like for like; on Linux and macOS everything runs natively.
    let (wsl, distro) = match host {
        BenchHost::WindowsWsl { distro } => (
            Process::Wsl {
                distro: distro.clone(),
            },
            distro.clone(),
        ),
        BenchHost::Unix => (Process::Native, String::new()),
    };
    let unix = matches!(host, BenchHost::Unix);
    let flows = repo.join("bench").join("flows");
    let flows_s = flows.display().to_string();
    let to_wsl = |p: &Path| {
        if unix {
            return p.display().to_string();
        }
        let s = p.display().to_string().replace('\\', "/");
        match s.split_once(":/") {
            Some((drive, rest)) => format!("/mnt/{}/{rest}", drive.to_lowercase()),
            None => s,
        }
    };
    let unc = |linux: &str| {
        if unix {
            linux.to_string()
        } else {
            format!(r"\\wsl.localhost\{distro}{}", linux.replace('/', r"\"))
        }
    };
    // The newest build, whichever target dir it went to: a stale one measures old code.
    let miniestro = env_or(
        "MINIESTRO_WINDOWS_BIN",
        &newest_build(repo, "miniestro.exe")
            .unwrap_or_else(|| repo.join("target").join("release").join("miniestro.exe"))
            .display()
            .to_string(),
    );
    let speedrun = env_or(
        "SPEEDRUN_BIN",
        "/opt/bench/speedrun/speedrun-v0.2.11-linux-x86_64/speedrun",
    );
    // On a Unix host, the newest build in this checkout, else MINIESTRO_LINUX_BIN.
    let local = || {
        newest_build(repo, "miniestro")
            .unwrap_or_else(|| repo.join("target").join("release").join("miniestro"))
            .display()
            .to_string()
    };
    let miniestro_linux = env_or(
        "MINIESTRO_LINUX_BIN",
        &if unix {
            local()
        } else {
            "/opt/bench/miniestro".into()
        },
    );
    let app_flows = app_flows(repo);
    let tam_flows = repo.join("bench").join("tam-flows");
    // The app suites' flows folders by scenario prefix, as a native tool and as a WSL one sees them.
    let suites = |dirs: &[(&str, &Path)], wsl: bool| -> BTreeMap<String, String> {
        dirs.iter()
            .map(|(k, d)| {
                (
                    k.to_string(),
                    if wsl {
                        to_wsl(d)
                    } else {
                        d.display().to_string()
                    },
                )
            })
            .collect()
    };
    let maestro_suites = [("app", app_flows.as_path()), ("tam", tam_flows.as_path())];
    // Maestro itself, launched as its maestro.bat does, but straight into the JVM so the
    // process measured is the one doing the work.
    let maestro_home = PathBuf::from(env_or(
        "MAESTRO_HOME",
        &repo
            .join("bench")
            .join("tools")
            .join(format!("maestro-{MAESTRO_VERSION}"))
            .join("maestro")
            .display()
            .to_string(),
    ));
    let java = real_java(unix);
    let maestro = |args: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = vec![
            java.clone(),
            "--enable-native-access=ALL-UNNAMED".into(),
            "-classpath".into(),
        ];
        v.push(maestro_home.join("lib").join("*").display().to_string());
        v.push("maestro.cli.AppKt".into());
        v.extend(args.iter().map(|a| a.to_string()));
        v
    };
    let mut all = vec![
        Tool {
            name: "miniestro-windows".into(),
            runner: Process::Native,
            test_argv: vec![
                miniestro.clone(),
                "test".into(),
                "--no-ansi".into(),
                "--device".into(),
                DEVICE.into(),
            ],
            version_argv: vec![miniestro.clone(), "--version".into()],
            env: vec![],
            flows_dir: flows_s.clone(),
            suite_dirs: suites(&maestro_suites, false),
            flow_ext: "yaml".into(),
            skips: vec![],
            install_files: vec![miniestro],
            agent_processes: vec!["miniestro-agent".into()],
            flow_variant: None,
        },
        Tool {
            name: "speedrun".into(),
            runner: wsl.clone(),
            test_argv: vec![
                speedrun.clone(),
                "test".into(),
                "--no-ansi".into(),
                "--device".into(),
                DEVICE.into(),
            ],
            version_argv: vec![speedrun.clone(), "--version".into()],
            env: vec![
                ("SPEEDRUN_NO_UPDATE_CHECK".into(), "1".into()),
                ("CI".into(), "1".into()),
            ],
            flows_dir: to_wsl(&flows),
            suite_dirs: suites(&maestro_suites, true),
            flow_ext: "yaml".into(),
            skips: vec![],
            install_files: vec![unc(&speedrun)],
            agent_processes: vec!["speedrun-agent".into()],
            flow_variant: None,
        },
        Tool {
            name: "miniestro".into(),
            runner: wsl,
            test_argv: vec![
                miniestro_linux.clone(),
                "test".into(),
                "--no-ansi".into(),
                "--device".into(),
                DEVICE.into(),
            ],
            version_argv: vec![miniestro_linux.clone(), "--version".into()],
            env: vec![],
            flows_dir: to_wsl(&flows),
            suite_dirs: suites(&maestro_suites, true),
            flow_ext: "yaml".into(),
            skips: vec![],
            install_files: vec![unc(&miniestro_linux)],
            agent_processes: vec!["miniestro-agent".into()],
            flow_variant: None,
        },
        Tool {
            name: "maestro".into(),
            runner: Process::Native,
            test_argv: maestro(&["test", "--device", DEVICE]),
            version_argv: maestro(&["--version"]),
            env: vec![
                ("MAESTRO_CLI_NO_ANALYTICS".into(), "1".into()),
                (
                    "MAESTRO_CLI_ANALYSIS_NOTIFICATION_DISABLED".into(),
                    "true".into(),
                ),
                ("MAESTRO_DISABLE_UPDATE_CHECK".into(), "true".into()),
            ],
            flows_dir: flows_s.clone(),
            suite_dirs: suites(&maestro_suites, false),
            flow_ext: "yaml".into(),
            skips: vec![],
            // Its lib/ folder; the Java 17 runtime it needs is not counted.
            install_files: vec![maestro_home.display().to_string()],
            agent_processes: vec!["dev.mobile.maestro".into()],
            flow_variant: None,
        },
    ];
    // The native Windows build is a Windows host's supplement.
    if unix {
        all.retain(|t| t.name != "miniestro-windows");
    }
    all
}

/// Speedrun's own benchmark app (github.com/hubastard/speedrun, bench/app): its flows, run from
/// that checkout next to this repository, with its prebuilt APK installed.
pub fn app_flows(repo: &Path) -> PathBuf {
    PathBuf::from(env_or(
        "MINIESTRO_BENCH_APP_FLOWS",
        &repo
            .parent()
            .unwrap()
            .join("speedrun")
            .join("bench")
            .join("app")
            .join("flows")
            .display()
            .to_string(),
    ))
}

/// The JVM itself, not the PATH's redirector to it (see schedule::java_home).
fn real_java(unix: bool) -> String {
    std::process::Command::new("java")
        .args(["-XshowSettings:properties", "-version"])
        .output()
        .ok()
        .and_then(|o| crate::schedule::java_home(&String::from_utf8_lossy(&o.stderr)))
        .map(|h| {
            Path::new(&h)
                .join("bin")
                .join(if unix { "java" } else { "java.exe" })
                .display()
                .to_string()
        })
        .unwrap_or_else(|| "java".into())
}

/// The platform the tools drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Android,
    /// A booted iOS simulator on a Mac.
    Ios,
    /// Web pages in Chrome: a field of its own, with its own tools.
    Web,
}

/// The web field's tools: each drives a headless Chrome of its own, natively on every host (no
/// device, no WSL), on Tester Army's web benchmark (bench/web-flows). Its scenarios are
/// `web/<flow>`. A phone field emulates the phone MINIESTRO_BENCH_EMULATE names (bench/web/phones.json).
/// An A/B job adds the base build's miniestro, MINIESTRO_WEB_BASE_BIN (`with_ab_base`).
pub fn web_tools(repo: &Path) -> Vec<Tool> {
    let base = std::env::var("MINIESTRO_WEB_BASE_BIN")
        .ok()
        .filter(|s| !s.is_empty());
    let all = if web_on_android() {
        web_android_tools(repo)
    } else {
        let phone = std::env::var("MINIESTRO_BENCH_EMULATE")
            .ok()
            .filter(|s| !s.is_empty());
        web_tools_in(repo, phone.as_deref(), Browser::from_env())
    };
    with_ab_base(all, base.as_deref())
}

/// `web_tools_for` in the browser given. In Firefox: miniestro `--device firefox`, and no Maestro
/// (its web mode drives Chrome only, through chromedriver and CDP).
pub fn web_tools_in(repo: &Path, phone: Option<&str>, browser: Browser) -> Vec<Tool> {
    let mut all = web_tools_for(repo, phone);
    if browser == Browser::Firefox {
        all.retain(|t| t.name != "maestro");
        for t in &mut all {
            t.test_argv
                .splice(3..3, ["--device".to_string(), "firefox".to_string()])
                .for_each(drop);
        }
    }
    all
}

/// Whether the web field is on Chrome on an Android device (MINIESTRO_BENCH_WEB_DEVICE=android).
pub fn web_on_android() -> bool {
    std::env::var("MINIESTRO_BENCH_WEB_DEVICE").is_ok_and(|d| d == "android")
}

/// The web field on Chrome on an Android device (MINIESTRO_BENCH_WEB_DEVICE=android; the device
/// the run's --device names): miniestro `--device android:<serial>`, Maestro through Chrome the
/// app (bench/web/maestro-android.mjs: its web mode drives a desktop Chrome only). The flows'
/// phone copies are the Pixel 7's, whose screen the device's is.
pub fn web_android_tools(repo: &Path) -> Vec<Tool> {
    let web = repo.join("bench").join("web");
    let on_device = ("MINIESTRO_BENCH_ANDROID".to_string(), DEVICE.to_string());
    let maestro_home = PathBuf::from(env_or(
        "MAESTRO_HOME",
        &repo
            .join("bench")
            .join("tools")
            .join(format!("maestro-{MAESTRO_VERSION}"))
            .join("maestro")
            .display()
            .to_string(),
    ));
    let maestro_bin = maestro_home.join("bin").join(if cfg!(windows) {
        "maestro.bat"
    } else {
        "maestro"
    });
    let mut all: Vec<Tool> = web_tools_for(repo, None);
    for t in &mut all {
        t.flow_variant = Some("android".into());
        match t.name.as_str() {
            "miniestro" => {
                t.test_argv
                    .splice(3..3, ["--device".to_string(), format!("android:{DEVICE}")]);
            }
            "maestro" => {
                let run = web.join("maestro-android.mjs").display().to_string();
                t.test_argv = vec!["node".into(), run.clone()];
                t.version_argv = vec!["node".into(), run, "--version".into()];
                t.env
                    .push(("MAESTRO_BIN".into(), maestro_bin.display().to_string()));
                t.env.push(on_device.clone());
            }
            _ => t.env.push(on_device.clone()),
        }
    }
    all
}

/// The field's tools and, given the base build's binary (an A/B job: web-bench's `ab_base`), a
/// second miniestro run from it (`AB_BASE`), told everything the field tells miniestro.
pub fn with_ab_base(tools: Vec<Tool>, base: Option<&str>) -> Vec<Tool> {
    with_ab_base_of(tools, base, "miniestro")
}

/// Which of the field's miniestro builds an Android A/B's base copies (android-bench's `ab_base`):
/// MINIESTRO_AB_BASE_OF, else `miniestro`. The Windows runner's field scores the native build,
/// `miniestro-windows` (#87).
pub fn ab_base_of(of: Option<String>) -> String {
    of.map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "miniestro".into())
}

/// `with_ab_base`, the base copying the field's tool named `of`.
pub fn with_ab_base_of(mut tools: Vec<Tool>, base: Option<&str>, of: &str) -> Vec<Tool> {
    let Some(bin) = base else { return tools };
    if let Some(v) = tools.iter().find(|t| t.name == of) {
        let mut b = v.clone();
        b.name = crate::schedule::AB_BASE.into();
        b.test_argv[0] = bin.into();
        b.version_argv = vec![bin.into(), "--version".into()];
        b.install_files = vec![bin.into()];
        tools.push(b);
    }
    tools
}

/// Why Maestro cannot be measured on Chrome 158 and later on Android: what its report says.
const MAESTRO_NO_TREE: &str = "maestro, which reads the page through Android's accessibility tree: from Chrome 158 an \
ordinary tab builds that tree only while an accessibility service runs, and Maestro's driver (its UiAutomation) \
suppresses every accessibility service while it is connected, so it sees no page";

/// The Android field's tools that can read the browser whose `dumpsys package` text this is, and
/// why the rest cannot: Maestro from Chrome 158 (Chromium 79d81f252e11). With no version (adb not
/// answering), every tool.
pub fn without_unreadable(all: Vec<Tool>, dumpsys: &str) -> (Vec<Tool>, Option<String>) {
    let major = dumpsys
        .lines()
        .find_map(|l| l.trim().strip_prefix("versionName="))
        .and_then(|v| v.split('.').next()?.trim().parse::<u32>().ok());
    if major.is_some_and(|m| m >= 158) {
        (
            all.into_iter().filter(|t| t.name != "maestro").collect(),
            Some(MAESTRO_NO_TREE.to_string()),
        )
    } else {
        (all, None)
    }
}

/// A run's tools (tools_for) and why any are left out: in the web field on a device
/// (MINIESTRO_BENCH_WEB_DEVICE=android), those that cannot read its browser (the package
/// MINIESTRO_ANDROID_BROWSER names, else Chrome), whose `dumpsys package` text `dumpsys` gives.
pub fn field_tools(
    repo: &Path,
    host: &BenchHost,
    platform: Platform,
    env: &dyn Fn(&str) -> Option<String>,
    dumpsys: &dyn Fn(&str) -> String,
) -> (Vec<Tool>, Option<String>) {
    let all = tools_for(repo, host, platform);
    if platform != Platform::Web || env("MINIESTRO_BENCH_WEB_DEVICE").as_deref() != Some("android")
    {
        return (all, None);
    }
    let pkg = env("MINIESTRO_ANDROID_BROWSER")
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "com.android.chrome".into());
    without_unreadable(all, &dumpsys(&pkg))
}

/// The browser a web field's tools drive, as its report names it: the label CI gives
/// (MINIESTRO_BENCH_BROWSER), on a device (MINIESTRO_BENCH_WEB_DEVICE=android) with its browser's
/// version (android_field_browser), else headless Chrome.
pub fn web_browser_label(
    env: &dyn Fn(&str) -> Option<String>,
    dumpsys: &dyn Fn(&str) -> String,
) -> String {
    let label = env("MINIESTRO_BENCH_BROWSER");
    if env("MINIESTRO_BENCH_WEB_DEVICE").as_deref() == Some("android") {
        return android_field_browser(
            label.as_deref(),
            env("MINIESTRO_ANDROID_BROWSER").as_deref(),
            dumpsys,
        );
    }
    label.unwrap_or_else(|| "headless Chrome, 1280 x 800 window".into())
}

/// A field's "Not measured" note: the one it was given (MINIESTRO_BENCH_NOT_MEASURED) and the one
/// found on the device, either or both.
pub fn not_measured(given: Option<String>, found: Option<String>) -> Option<String> {
    let parts: Vec<String> = [given, found]
        .into_iter()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// The Android field's browser label (MINIESTRO_BENCH_BROWSER) with the browser it ran: the
/// package's version (the first versionName in its `dumpsys package` text) and the package,
/// Chromium for a Chromium build (org.chromium.chrome). The label alone when there is none.
pub fn android_browser_named(label: &str, pkg: &str, dumpsys: &str) -> String {
    let version = dumpsys
        .lines()
        .find_map(|l| l.trim().strip_prefix("versionName="))
        .map(str::trim)
        .filter(|v| !v.is_empty());
    match version {
        Some(v) => {
            let name = if pkg.starts_with("org.chromium.") {
                "Chromium"
            } else {
                "Chrome"
            };
            format!("{label}: {name} {v} ({pkg})")
        }
        None => label.to_string(),
    }
}

/// The Android field's browser as its report names it: the label (MINIESTRO_BENCH_BROWSER) with
/// the browser package's version, the package MINIESTRO_ANDROID_BROWSER names (else Chrome's);
/// `dumpsys` is the device's `dumpsys package <pkg>` text.
pub fn android_field_browser(
    label: Option<&str>,
    pkg: Option<&str>,
    dumpsys: impl Fn(&str) -> String,
) -> String {
    let pkg = pkg
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("com.android.chrome");
    android_browser_named(
        label.unwrap_or("Chrome on an Android device"),
        pkg,
        &dumpsys(pkg),
    )
}

/// `adb -s <serial> shell dumpsys package <pkg>` with the adb at `adb`, for
/// android_field_browser: its output, nothing when adb cannot be run.
pub fn dumpsys_with<'a>(adb: &'a Path, serial: &'a str) -> impl Fn(&str) -> String + 'a {
    move |pkg| {
        std::process::Command::new(adb)
            .args(["-s", serial, "shell", "dumpsys", "package", pkg])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    }
}

/// The phones a field can emulate, by name: their viewport (bench/web/phones.json has the rest).
fn phone_size(name: &str) -> (u32, u32) {
    match name {
        "pixel-7" => (412, 839),
        _ => (1280, 800),
    }
}

/// `web_tools` for a desktop field (`None`) or the phone named: every tool told it its own way
/// (miniestro `--emulate`, the code tools MINIESTRO_BENCH_EMULATE, Maestro the one setting its web
/// mode has, the window size).
pub fn web_tools_for(repo: &Path, phone: Option<&str>) -> Vec<Tool> {
    let flows = repo.join("bench").join("web-flows");
    let web = |dir: &Path| -> BTreeMap<String, String> {
        [("web".to_string(), dir.display().to_string())]
            .into_iter()
            .collect()
    };
    let miniestro = env_or(
        "MINIESTRO_WEB_BIN",
        &newest_build(
            repo,
            if cfg!(windows) {
                "miniestro.exe"
            } else {
                "miniestro"
            },
        )
        .unwrap_or_else(|| {
            repo.join("target").join("release").join(if cfg!(windows) {
                "miniestro.exe"
            } else {
                "miniestro"
            })
        })
        .display()
        .to_string(),
    );
    let maestro_home = PathBuf::from(env_or(
        "MAESTRO_HOME",
        &repo
            .join("bench")
            .join("tools")
            .join(format!("maestro-{MAESTRO_VERSION}"))
            .join("maestro")
            .display()
            .to_string(),
    ));
    let java = real_java(!cfg!(windows));
    let maestro = |args: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = vec![
            java.clone(),
            "--enable-native-access=ALL-UNNAMED".into(),
            "-classpath".into(),
        ];
        v.push(maestro_home.join("lib").join("*").display().to_string());
        v.push("maestro.cli.AppKt".into());
        v.extend(args.iter().map(|a| a.to_string()));
        v
    };
    let screen = phone.map(phone_size).unwrap_or((1280, 800));
    vec![
        Tool {
            name: "miniestro".into(),
            runner: Process::Native,
            test_argv: vec![
                miniestro.clone(),
                "--platform".into(),
                "web".into(),
                "test".into(),
                "--no-ansi".into(),
            ],
            version_argv: vec![miniestro.clone(), "--version".into()],
            env: phone
                .map(|p| vec![("MINIESTRO_EMULATE".to_string(), p.to_string())])
                .unwrap_or_default(),
            flows_dir: flows.display().to_string(),
            suite_dirs: web(&flows),
            flow_ext: "yaml".into(),
            skips: vec![],
            install_files: vec![miniestro],
            agent_processes: vec![],
            flow_variant: phone.map(String::from),
        },
        Tool {
            name: "maestro".into(),
            runner: Process::Native,
            // Its web mode: a flow's url: is its app; headless, as every tool here runs.
            // Its window the size every tool has (its own default is 1024 x 768): the desktop
            // field's 1280 x 800, or the phone's viewport (no touch or user agent in its web mode).
            test_argv: maestro(&[
                "test",
                "--headless",
                "--screen-size",
                &format!("{}x{}", screen.0, screen.1),
            ]),
            version_argv: maestro(&["--version"]),
            env: vec![
                ("MAESTRO_CLI_NO_ANALYTICS".into(), "1".into()),
                (
                    "MAESTRO_CLI_ANALYSIS_NOTIFICATION_DISABLED".into(),
                    "true".into(),
                ),
                ("MAESTRO_DISABLE_UPDATE_CHECK".into(), "true".into()),
            ],
            flows_dir: flows.display().to_string(),
            suite_dirs: web(&flows),
            flow_ext: "yaml".into(),
            skips: vec![],
            install_files: vec![maestro_home.display().to_string()],
            agent_processes: vec![],
            flow_variant: phone.map(String::from),
        },
    ]
}

/// The tools for a platform: on iOS, each told so its own way (a flag, or MINIESTRO_BENCH_PLATFORM).
/// Agent memory is sampled through adb, so on iOS no tool has device processes to sample; the
/// native Windows build has no part (iOS is a Mac's).
pub fn tools_for(repo: &Path, host: &BenchHost, platform: Platform) -> Vec<Tool> {
    if platform == Platform::Web {
        return web_tools(repo);
    }
    let mut all = tools(repo, host);
    if platform == Platform::Android {
        // An A/B job (android-bench's ab_base): the base ref's build of the field's miniestro.
        let base = std::env::var("MINIESTRO_AB_BASE_BIN")
            .ok()
            .filter(|s| !s.is_empty());
        return with_ab_base_of(
            all,
            base.as_deref(),
            &ab_base_of(std::env::var("MINIESTRO_AB_BASE_OF").ok()),
        );
    }
    if platform == Platform::Ios {
        all.retain(|t| t.name != "miniestro-windows");
        for t in &mut all {
            t.agent_processes.clear();
            // The Settings scenarios as iOS's Settings app has them (bench/flows-ios).
            if t.flows_dir.ends_with("flows") {
                t.flows_dir.push_str("-ios");
            }
            let ios = || ["--platform".to_string(), "ios".to_string()];
            match t.name.as_str() {
                // Global flags, before the command.
                "miniestro" => t.test_argv.splice(1..1, ios()).for_each(drop),
                "speedrun" => {
                    let at = t
                        .test_argv
                        .iter()
                        .position(|a| a == "test")
                        .map_or(1, |i| i + 1);
                    t.test_argv
                        .splice(at..at, ["-p".to_string(), "ios".to_string()])
                        .for_each(drop);
                }
                "maestro" => {
                    let at = t
                        .test_argv
                        .iter()
                        .position(|a| a == "test")
                        .unwrap_or(t.test_argv.len());
                    t.test_argv.splice(at..at, ios()).for_each(drop);
                }
                _ => t
                    .env
                    .push(("MINIESTRO_BENCH_PLATFORM".into(), "ios".into())),
            }
        }
    }
    all
}

//! The `miniestro` command: `miniestro test` takes `maestro test`'s arguments.
//!
//! Exit status: 0 everything passed, 1 a flow failed (or `lint` found a problem), 2 the run
//! could not start (bad arguments, missing files, no device).

use anyhow::{anyhow, bail, Result};
use miniestro::android::{devices, AndroidDevice};
use miniestro::args::{Cli, Command, LintArgs, SessionCmd, TestArgs};
use miniestro::device::Device;
use miniestro::flow::{Cmd, Flow, Step};
use miniestro::mcp::object;
use miniestro::report::{summary, FlowReport, ShortDuration, SuiteReport};
use miniestro::runner::{FlowStatus, RunOptions, Runner, StepResult, StepStatus};
use miniestro::workspace::collect_stated;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() -> ExitCode {
    // The run's `phases:` line counts miniestro's own start from here.
    miniestro::phases::mark_process_start();
    // A sweeper another miniestro started as it ended (Windows): see chrome::sweep_after_exit.
    #[cfg(windows)]
    if let Some(parent) = miniestro::chrome::sweeper_for(&std::env::args().collect::<Vec<_>>()) {
        miniestro::chrome::run_sweeper(parent);
        return ExitCode::SUCCESS;
    }
    let cli = miniestro::args::from_env();
    if !["android", "ios", "web"].contains(&cli.platform.as_str()) {
        eprintln!(
            "miniestro: `--platform` is android, ios or web, not {}",
            cli.platform
        );
        return ExitCode::from(2);
    }
    set_launch_env(&cli);
    let result = match &cli.command {
        Command::Test(a) if a.continuous => continuous(&cli, a),
        Command::Test(a) => test(&cli, a),
        Command::Lint(a) => lint(a),
        Command::Devices => list_devices(&cli.platform),
        Command::Hierarchy { all } => hierarchy(&cli, *all),
        Command::Mcp => mcp(&cli),
        Command::Skills { dir, print } => skills(dir.clone(), *print),
        Command::Doctor => doctor(&cli.platform),
        Command::Session(SessionCmd::Start { app }) => session_start(&cli, app),
        Command::Session(SessionCmd::Serve { app }) => session_serve(&cli, app),
        Command::Session(SessionCmd::Log) => session_call(json_op("log")),
        Command::Session(SessionCmd::Save { path }) => session_save(path),
        Command::Session(SessionCmd::Clear) => session_call(json_op("clear")),
        Command::Session(SessionCmd::Stop) => session_call(json_op("stop")),
        Command::Look { all } => {
            session_call(object([("op", "look".into()), ("all", (*all).into())]))
        }
        Command::Do { commands } => session_call(object([
            ("op", "do".into()),
            ("commands", commands.clone().into()),
        ])),
        Command::Latency { count } => latency(&cli, *count),
        Command::Screenshot { path } => screenshot(
            &cli,
            path.clone()
                .unwrap_or_else(|| PathBuf::from("screenshot.png")),
        ),
    };
    // The profiles the run's browsers left, removed after it exits (Windows).
    #[cfg(windows)]
    miniestro::chrome::sweep_after_exit();
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("miniestro: {e:#}");
            ExitCode::from(2)
        }
    }
}

// ---- session ----
//
// `session start` spawns `session serve`, which holds the device and listens on a local port.
// The other commands send it one JSON line (with the token from the session file) and print
// the reply's text; the reply's `code` is their exit status.

fn session_file() -> PathBuf {
    std::env::var_os("MINIESTRO_SESSION_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("miniestro-session.json"))
}

fn json_op(op: &str) -> serde_json::Value {
    object([("op", op.into())])
}

fn session_start(cli: &Cli, app: &str) -> Result<u8> {
    let file = session_file();
    if file.exists() && session_call(json_op("ping")).is_ok() {
        bail!("a session is already running: `miniestro session stop` first");
    }
    let _ = std::fs::remove_file(&file);
    let mut serve = std::process::Command::new(std::env::current_exe()?);
    serve.args(["--platform", &cli.platform]);
    if let Some(d) = &cli.device {
        serve.args(["--device", d]);
    }
    if cli.headed {
        serve.arg("--headed");
    }
    if let Some(phone) = &cli.emulate {
        serve.args(["--emulate", phone]);
    }
    // The session outlives this command: its errors go to a log file, not to our pipes, and
    // it must not inherit our stdout and stderr (whoever reads them would wait for it to end).
    let log = file.with_extension("log");
    serve
        .args(["session", "serve", "--app", app])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::fs::File::create(&log)?);
    keep_std_handles_to_ourselves();
    let mut child = serve.spawn()?;
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !file.exists() {
        if let Some(status) = child.try_wait()? {
            let err = std::fs::read_to_string(&log).unwrap_or_default();
            bail!("the session did not start ({status}): {}", err.trim());
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            bail!("the session did not start within 60 s");
        }
        // A stat every 10 ms: the command returns within ~5 ms of the session being ready.
        std::thread::sleep(Duration::from_millis(10));
    }
    println!("session started for {app}: `miniestro look`, `miniestro do <command>...`, `miniestro session save <file>`");
    Ok(0)
}

/// Windows hands every inheritable handle to a child process, our own stdout and stderr
/// included; a child that outlives us would then hold the pipes of whoever runs us.
fn keep_std_handles_to_ourselves() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{SetHandleInformation, HANDLE_FLAG_INHERIT};
        use windows_sys::Win32::System::Console::{
            GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
        };
        for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            // SAFETY: plain Win32 calls on this process's own standard handles.
            unsafe {
                SetHandleInformation(GetStdHandle(which), HANDLE_FLAG_INHERIT, 0);
            }
        }
    }
}

/// 128 bits from the OS, so a local user cannot guess the token from the session's clock.
fn session_token() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|e| anyhow!("the session's token needs the OS random source: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// The file the other commands read: its port and token, for this user alone.
fn write_session_file(file: &Path, port: u16, token: &str) -> std::io::Result<()> {
    let text = object([("port", port.into()), ("token", token.into())]).to_string();
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut f = options.open(file)?;
    // `mode` shapes only a file it creates: one left behind by an older run keeps its own.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    f.write_all(text.as_bytes())
}

/// Reads one connection's request on a thread of its own, and hands it to the session if it
/// came within `timeout` and names the token.
fn spawn_session_read(
    stream: std::net::TcpStream,
    token: String,
    tx: std::sync::mpsc::Sender<(std::net::TcpStream, serde_json::Value)>,
    timeout: Duration,
) {
    use std::io::BufRead;
    std::thread::spawn(move || {
        let _ = stream.set_read_timeout(Some(timeout));
        let mut line = String::new();
        if std::io::BufReader::new(&stream)
            .read_line(&mut line)
            .is_err()
        {
            return;
        }
        let Ok(req) = serde_json::from_str::<serde_json::Value>(&line) else {
            return;
        };
        if req["token"] != token.as_str() {
            return;
        }
        let _ = tx.send((stream, req));
    });
}

/// How long a connection may take to send its one line.
const SESSION_READ: Duration = Duration::from_secs(30);

/// Accepts connections, each read on a thread of its own, so a client that never sends its
/// line cannot hold up the client after it.
fn accept_session_reads(
    listener: std::net::TcpListener,
    token: String,
    tx: std::sync::mpsc::Sender<(std::net::TcpStream, serde_json::Value)>,
    timeout: Duration,
) {
    for stream in listener.incoming().flatten() {
        spawn_session_read(stream, token.clone(), tx.clone(), timeout);
    }
}

fn session_serve(cli: &Cli, app: &str) -> Result<u8> {
    let serial = pick_devices(cli, 1)?.remove(0);
    let mut dev = connect(&cli.platform, &serial, true)?;
    let mut session = miniestro::session::Session::new(app, RunOptions::default())?;
    let listener = std::net::TcpListener::bind(std::net::SocketAddr::from(([127, 0, 0, 1], 0)))?;
    let token = session_token()?;
    let file = session_file();
    write_session_file(&file, listener.local_addr()?.port(), &token)?;
    // Each connection's line is read on a thread of its own: a client that never sends one
    // cannot hold up the client after it. The device and the session stay on this thread.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || accept_session_reads(listener, token, tx.clone(), SESSION_READ));
    while let Ok((mut stream, req)) = rx.recv() {
        let (code, text, stop) = match req["op"].as_str().unwrap_or("") {
            "ping" => (0, String::new(), false),
            "look" => match dev.screen() {
                Ok(s) if req["all"] == true => (
                    0,
                    s.elements
                        .iter()
                        .map(|e| {
                            format!(
                                "{}{} {}",
                                "  ".repeat(e.depth as usize),
                                e.label(),
                                e.bounds
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                    false,
                ),
                Ok(s) => (0, miniestro::mcp::describe_screen(&s), false),
                Err(e) => (1, format!("{e:#}"), false),
            },
            "do" => {
                let commands: Vec<String> = req["commands"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|c| c.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let results = session.run(dev.as_mut(), &commands);
                let failed = results.iter().any(|r| !r.passed);
                let text = results
                    .iter()
                    .map(|r| match &r.error {
                        None => format!("✓ {} ({} ms)", r.command, r.duration_ms),
                        Some(e) => format!("✗ {}: {e}", r.command),
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                (u8::from(failed), text, false)
            }
            "log" => (0, session.log().join("\n"), false),
            "flow" => (0, session.flow_yaml(), false),
            "clear" => {
                session.clear();
                (0, "cleared".into(), false)
            }
            "stop" => (0, "session stopped".into(), true),
            other => (2, format!("unknown session request {other}"), false),
        };
        let _ = writeln!(
            stream,
            "{}",
            object([("code", code.into()), ("text", text.into())])
        );
        if stop {
            break;
        }
    }
    let _ = std::fs::remove_file(&file);
    Ok(0)
}

/// Sends a request to the running session; the reply's text and exit status.
fn session_request(mut req: serde_json::Value) -> Result<(u8, String)> {
    use std::io::BufRead;
    let file = session_file();
    let state: serde_json::Value = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .ok_or_else(|| {
            anyhow!("no session is running: `miniestro session start --app <appId>` first")
        })?;
    req["token"] = state["token"].clone();
    let port = state["port"].as_u64().unwrap_or(0) as u16;
    let mut stream =
        std::net::TcpStream::connect(std::net::SocketAddr::from(([127, 0, 0, 1], port))).map_err(
            |_| {
                let _ = std::fs::remove_file(&file);
                anyhow!("no session is running (it ended): `miniestro session start --app <appId>`")
            },
        )?;
    writeln!(stream, "{req}")?;
    let mut line = String::new();
    std::io::BufReader::new(&stream).read_line(&mut line)?;
    let reply: serde_json::Value =
        serde_json::from_str(&line).map_err(|_| anyhow!("the session ended without an answer"))?;
    Ok((
        reply["code"].as_u64().unwrap_or(2) as u8,
        reply["text"].as_str().unwrap_or("").to_string(),
    ))
}

fn session_call(req: serde_json::Value) -> Result<u8> {
    let (code, text) = session_request(req)?;
    if !text.is_empty() {
        println!("{text}");
    }
    Ok(code)
}

fn session_save(path: &Path) -> Result<u8> {
    let (code, yaml) = session_request(json_op("flow"))?;
    if code != 0 {
        bail!("{yaml}");
    }
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, &yaml)?;
    println!("saved {}", path.display());
    Ok(0)
}

const SKILL: &str = include_str!("SKILL.md");

fn skills(dir: Option<PathBuf>, print: bool) -> Result<u8> {
    if print {
        print!("{SKILL}");
        return Ok(0);
    }
    let dir = match dir {
        Some(d) => d,
        None => {
            let home = std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .ok_or_else(|| anyhow!("no home folder: give --dir"))?;
            PathBuf::from(home)
                .join(".claude")
                .join("skills")
                .join("miniestro")
        }
    };
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("SKILL.md");
    std::fs::write(&path, SKILL)?;
    println!("installed {}", path.display());
    Ok(0)
}

/// Each check prints ✓ or ✗ with what it found; a missing adb fails the doctor.
fn doctor(platform: &str) -> Result<u8> {
    let run = |cmd: &Path, args: &[&str]| -> Option<String> {
        let out = std::process::Command::new(cmd).args(args).output().ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).to_string())
    };
    let mut ok = true;
    if platform == "web" {
        match miniestro::chrome::find_chrome() {
            Ok(p) => println!("✓ Chrome: {}", p.display()),
            Err(e) => {
                ok = false;
                println!("✗ Chrome: {e:#}");
            }
        }
    } else if platform == "ios" {
        // The agent, built for the simulator once (about a minute) and kept: a CI job can build
        // it before the jobs that run flows.
        match ios::built_agent() {
            Ok(x) => println!("✓ iOS agent: {}", x.display()),
            Err(e) => {
                ok = false;
                println!("✗ iOS agent: {e:#}");
            }
        }
    } else {
        let adb = miniestro::android::adb_path();
        match run(&adb, &["version"]) {
            Some(v) => println!(
                "✓ adb {} ({})",
                v.lines()
                    .next()
                    .unwrap_or("")
                    .trim_start_matches("Android Debug Bridge version "),
                adb.display()
            ),
            None => {
                ok = false;
                println!("✗ adb: not found (install Android platform-tools, or set ANDROID_HOME)");
            }
        }
        match devices() {
            Ok(d) if !d.is_empty() => println!("✓ devices: {}", d.join(", ")),
            Ok(_) => println!("✗ devices: none connected (start an emulator or plug in a phone)"),
            Err(e) => println!("✗ devices: {e}"),
        }
    }
    match run(Path::new("curl"), &["--version"]) {
        Some(v) => println!("✓ curl {}", v.split_whitespace().nth(1).unwrap_or("")),
        None => println!("✗ curl: not found (scripts' http needs it)"),
    }
    Ok(if ok { 0 } else { 1 })
}

fn latency(cli: &Cli, count: usize) -> Result<u8> {
    if cli.platform != "android" {
        bail!(
            "latency measures the Android agent's round trips; it does not run on {} yet",
            cli.platform
        );
    }
    let serial = pick_devices(cli, 1)?.remove(0);
    let mut d = AndroidDevice::connect(&serial)?;
    println!("{serial}, {count} round trips each:");
    let mut measure =
        |name: &str, op: &mut dyn FnMut(&mut AndroidDevice) -> Result<()>| -> Result<()> {
            let mut samples = Vec::with_capacity(count);
            for _ in 0..count.max(1) {
                let t = std::time::Instant::now();
                op(&mut d)?;
                samples.push(t.elapsed());
            }
            let s = miniestro::latency::Summary::of(&samples).expect("at least one sample");
            let ms = |d: Duration| d.as_secs_f64() * 1000.0;
            println!(
                "{name:<11} p50 {:>7.1} ms   p95 {:>7.1} ms   max {:>7.1} ms",
                ms(s.p50),
                ms(s.p95),
                ms(s.max)
            );
            Ok(())
        };
    measure("ping", &mut |d| d.ping())?;
    measure("screen", &mut |d| d.screen().map(|_| ()))?;
    measure("screenshot", &mut |d| d.screenshot().map(|_| ()))?;
    Ok(0)
}

fn list_devices(platform: &str) -> Result<u8> {
    if platform == "web" {
        println!("chrome ({})", miniestro::chrome::find_chrome()?.display());
        return Ok(0);
    }
    for d in devices()? {
        println!("{d}");
    }
    Ok(0)
}

/// Simulators are driven through xcrun, which only macOS has: elsewhere every iOS path ends
/// here with that said, and the binary leaves out the iOS code and the agent sources it carries.
#[cfg(target_os = "macos")]
mod ios {
    pub use miniestro::ios::{agent_answers, built_agent, devices, install};

    pub fn connect(udid: &str) -> anyhow::Result<Box<dyn miniestro::device::Device>> {
        Ok(Box::new(miniestro::ios::IosDevice::connect(udid)?))
    }
}

#[cfg(not(target_os = "macos"))]
mod ios {
    use anyhow::{bail, Result};
    use std::path::{Path, PathBuf};

    const NEEDS_MAC: &str = "iOS simulators need macOS (xcrun)";

    pub fn agent_answers(_: &str) -> bool {
        false
    }
    pub fn built_agent() -> Result<PathBuf> {
        bail!(NEEDS_MAC)
    }
    pub fn devices() -> Result<Vec<String>> {
        bail!(NEEDS_MAC)
    }
    pub fn install(_: &str, _: &Path) -> Result<()> {
        bail!(NEEDS_MAC)
    }
    pub fn connect(_: &str) -> Result<Box<dyn miniestro::device::Device>> {
        bail!(NEEDS_MAC)
    }
}

/// Connects to a device of the run's platform: an Android device over adb, an iOS
/// simulator, or an apksim instance named `apksim:PORT` (its control channel).
fn connect(platform: &str, serial: &str, animations_off: bool) -> Result<Box<dyn Device>> {
    if let Some(port) = serial.strip_prefix("apksim:") {
        let port: u16 = port
            .parse()
            .map_err(|_| anyhow!("apksim port `{port}` is not a number (apksim:PORT)"))?;
        return Ok(Box::new(miniestro::apksim::ApksimDevice::connect(port)?));
    }
    Ok(match platform {
        "ios" => ios::connect(serial)?,
        "web" => Box::new(miniestro::web::connect(serial)?),
        _ => Box::new(AndroidDevice::connect_with(serial, animations_off)?),
    })
}

fn pick_devices(cli: &Cli, want: usize) -> Result<Vec<String>> {
    if cli.platform == "web" {
        // A browser each: Chrome unless --device names another (a path, or ws:// to attach).
        let named: Vec<String> = match &cli.device {
            Some(list) => list.split(',').map(|s| s.trim().to_string()).collect(),
            None => vec!["chrome".to_string(); want.max(1)],
        };
        for d in &named {
            if let miniestro::web::Target::Path(p) = miniestro::web::target(d) {
                if !Path::new(&p).is_file() {
                    bail!("no browser at {p} (--device is chrome, firefox, safari, a browser's path, or ws://... to attach)");
                }
            }
        }
        if named.len() < want {
            bail!("{want} browsers were asked for, {} are named", named.len());
        }
        return Ok(named);
    }
    let ios = cli.platform == "ios";
    // Simulators named whose agents answer are booted: no `simctl list` (a process and a
    // CoreSimulator round trip on every run).
    if let (true, Some(list)) = (ios, &cli.device) {
        let named: Vec<String> = list.split(',').map(|s| s.trim().to_string()).collect();
        if named.len() >= want.max(1) && named.iter().all(|d| ios::agent_answers(d)) {
            return Ok(named);
        }
    }
    // A device named here or by MINIESTRO_DEVICE is taken as named, before any listing: an
    // apksim instance is not in adb's list (its connect is the check).
    let named: Option<Vec<String>> = cli
        .device
        .clone()
        .or_else(|| std::env::var("MINIESTRO_DEVICE").ok())
        .map(|list| list.split(',').map(|s| s.trim().to_string()).collect());
    let apksim_only = named
        .as_ref()
        .is_some_and(|l| !l.is_empty() && l.iter().all(|d| d.starts_with("apksim:")));
    let mut connected = if apksim_only {
        Vec::new()
    } else if ios {
        ios::devices()?
    } else {
        devices()?
    };
    if !ios
        && connected.is_empty()
        && cli.device.is_none()
        && (cli.auto_start_emulator || cli.start_emulator.is_some())
    {
        connected.push(miniestro::android::start_emulator(
            cli.start_emulator.as_deref(),
            Duration::from_secs(300),
        )?);
    }
    let chosen: Vec<String> = match named {
        Some(list) => list,
        None => connected.iter().take(want.max(1)).cloned().collect(),
    };
    if chosen.is_empty() {
        bail!(
            "{}",
            if ios {
                "no iOS simulator is booted (xcrun simctl list devices booted lists none)"
            } else {
                "no Android device is connected (adb devices lists none)"
            }
        );
    }
    for d in &chosen {
        if !d.starts_with("apksim:") && !connected.contains(d) {
            bail!(
                "device {d} is not connected ({}: {})",
                if ios {
                    "booted simulators"
                } else {
                    "adb devices"
                },
                if connected.is_empty() {
                    "none".into()
                } else {
                    connected.join(", ")
                }
            );
        }
    }
    if chosen.len() < want {
        bail!(
            "{want} devices were asked for, {} are connected",
            chosen.len()
        );
    }
    Ok(chosen)
}

fn mcp(cli: &Cli) -> Result<u8> {
    use std::io::BufRead;
    let device = cli.device.clone();
    let platform = cli.platform.clone();
    let mut server = miniestro::mcp::McpServer::new(Box::new(move || {
        // The devices listed only when none is named.
        let serial = match &device {
            Some(d) => d.clone(),
            None if platform == "web" => "chrome".to_string(),
            None => {
                let connected = if platform == "ios" {
                    ios::devices()?
                } else {
                    devices()?
                };
                connected.first().cloned().ok_or_else(|| {
                    anyhow!(
                        "no {} is connected",
                        if platform == "ios" {
                            "iOS simulator"
                        } else {
                            "Android device"
                        }
                    )
                })?
            }
        };
        connect(&platform, &serial, true)
    }));
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<serde_json::Value>(&line) {
            Ok(msg) => server.handle(&msg),
            Err(e) => Some(object([
                ("jsonrpc", "2.0".into()),
                ("id", serde_json::Value::Null),
                (
                    "error",
                    object([("code", (-32700).into()), ("message", e.to_string().into())]),
                ),
            ])),
        };
        if let Some(r) = reply {
            writeln!(out, "{r}")?;
            out.flush()?;
        }
    }
    Ok(0)
}

fn screenshot(cli: &Cli, path: PathBuf) -> Result<u8> {
    let serial = pick_devices(cli, 1)?.remove(0);
    let mut d = connect(&cli.platform, &serial, false)?;
    std::fs::write(&path, d.screenshot()?)?;
    println!("{}", path.display());
    Ok(0)
}

fn hierarchy(cli: &Cli, all: bool) -> Result<u8> {
    let serial = pick_devices(cli, 1)?.remove(0);
    let mut d = connect(&cli.platform, &serial, false)?;
    let s = d.screen()?;
    for (i, e) in s.elements.iter().enumerate() {
        if !all && !s.matchable(i) {
            continue;
        }
        let b = e.bounds;
        println!(
            "{:indent$}{} [{},{} {}x{}]{}{}{}",
            "",
            e.class.rsplit('.').next().unwrap_or(""),
            b.left,
            b.top,
            b.width(),
            b.height(),
            if e.label().is_empty() {
                String::new()
            } else {
                format!(" \"{}\"", e.label())
            },
            if e.id.is_empty() {
                String::new()
            } else {
                format!(" #{}", e.id.rsplit('/').next().unwrap_or(""))
            },
            if e.clickable() { " clickable" } else { "" },
            indent = e.depth as usize * 2
        );
    }
    Ok(0)
}

// ---- lint ----

fn lint(a: &LintArgs) -> Result<u8> {
    if a.paths.is_empty() {
        bail!("give flow files or folders to check");
    }
    let mut problems = Vec::new();
    let mut checked = 0;
    // Sub-flows read and parsed once, however many flows run them.
    let mut subs = HashMap::new();
    for p in &a.paths {
        let Ok(stat) = std::fs::metadata(p) else {
            bail!("{} does not exist", p.display())
        };
        match collect_stated(std::slice::from_ref(p), &[Some(stat)], &[], &[], None) {
            Ok(sel) => {
                for f in &sel.flows {
                    checked += 1;
                    let mut seen = HashSet::new();
                    lint_flow(f, &mut seen, &mut subs, &mut problems);
                }
            }
            Err(e) => problems.push(format!("{e:#}")),
        }
    }
    if problems.is_empty() {
        println!("{checked} flows OK");
        Ok(0)
    } else {
        for p in &problems {
            println!("✗ {p}");
        }
        println!(
            "{} problem{} in {checked} flows",
            problems.len(),
            if problems.len() == 1 { "" } else { "s" }
        );
        Ok(1)
    }
}

/// Checks the files a flow refers to exist and parse, following runFlow without looping.
fn lint_flow(
    f: &Flow,
    seen: &mut HashSet<PathBuf>,
    subs: &mut HashMap<PathBuf, Result<Arc<Flow>, String>>,
    problems: &mut Vec<String>,
) {
    let Some(path) = &f.path else { return };
    let canon = path.canonicalize().unwrap_or(path.clone());
    if !seen.insert(canon.clone()) {
        problems.push(format!(
            "{}: runFlow calls itself in a loop",
            path.display()
        ));
        return;
    }
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut files = Vec::new();
    let all: Vec<&Step> = f
        .config
        .on_flow_start
        .iter()
        .chain(&f.config.on_flow_complete)
        .chain(&f.commands)
        .collect();
    for s in all {
        refs(&s.cmd, &mut files);
    }
    for (kind, file) in files {
        if file.contains("${") {
            continue;
        }
        let p = dir.join(&file);
        if !p.exists() {
            problems.push(format!("{}: {kind} {file}: no such file", path.display()));
            continue;
        }
        if kind == "runFlow" {
            // A parse error is kept as its message and named again for each reference.
            let parsed = subs
                .entry(p.clone())
                .or_insert_with(|| {
                    std::fs::read_to_string(&p)
                        .map_err(anyhow::Error::from)
                        .and_then(|t| Ok(miniestro::flow::parse_flow(&t, Some(&p))?))
                        .map(Arc::new)
                        .map_err(|e| format!("{e:#}"))
                })
                .clone();
            match parsed {
                Ok(sub) => lint_flow(&sub, seen, subs, problems),
                Err(e) => problems.push(e),
            }
        }
    }
    seen.remove(&canon);
}

fn refs(c: &Cmd, out: &mut Vec<(&'static str, String)>) {
    let nested: &[Step] = match c {
        Cmd::RunFlow(r) => {
            if let Some(f) = &r.file {
                out.push(("runFlow", f.clone()));
            }
            &r.commands
        }
        Cmd::Retry(r) => {
            if let Some(f) = &r.file {
                out.push(("runFlow", f.clone()));
            }
            &r.commands
        }
        Cmd::Repeat { commands, .. } => commands,
        Cmd::RunScript { file, .. } => {
            out.push(("runScript", file.clone()));
            &[]
        }
        _ => &[],
    };
    for s in nested {
        refs(&s.cmd, out);
    }
}

// ---- test ----

struct Ui {
    ansi: bool,
}

impl Ui {
    fn paint(&self, code: &str, s: &str) -> String {
        self.painted(code, s).to_string()
    }
    /// `s` in colour, written where it goes: no String of its own.
    fn painted<'a>(&self, code: &'a str, s: &'a str) -> Painted<'a> {
        Painted {
            ansi: self.ansi,
            code,
            s,
        }
    }
    fn step(&self, shard: Option<usize>, s: &StepResult) {
        let (word, code) = match s.status {
            StepStatus::Passed => ("COMPLETED", "32"),
            StepStatus::Failed => ("FAILED", "31"),
            StepStatus::Warned => ("WARNED", "33"),
            StepStatus::Skipped => ("SKIPPED", "90"),
        };
        // Written straight into the locked stdout (a step's lines stay together): no String
        // built for the line first.
        let mut out = std::io::stdout().lock();
        let prefix = |out: &mut std::io::StdoutLock| match shard {
            Some(n) => write!(out, "[shard {n}] "),
            None => Ok(()),
        };
        let _ = prefix(&mut out);
        let _ = write!(
            out,
            "{:indent$}{}... {} {}",
            "",
            s.name,
            self.painted(code, word),
            ShortDuration(s.duration),
            indent = 2 * s.depth.saturating_sub(1)
        );
        if let Some(e) = &s.error {
            if s.status != StepStatus::Passed {
                let _ = writeln!(out);
                let _ = prefix(&mut out);
                let _ = write!(out, "    {}", self.painted(code, e));
            }
        }
        let _ = writeln!(out);
    }
}

struct Painted<'a> {
    ansi: bool,
    code: &'a str,
    s: &'a str,
}

impl std::fmt::Display for Painted<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.ansi {
            write!(f, "\x1b[{}m{}\x1b[0m", self.code, self.s)
        } else {
            f.write_str(self.s)
        }
    }
}

fn fmt_ms(d: Duration) -> String {
    ShortDuration(d).to_string()
}

/// `test --continuous`: a run, then another each time the flows change, until interrupted.
fn continuous(cli: &Cli, a: &TestArgs) -> Result<u8> {
    let mut seen = miniestro::workspace::snapshot(&a.paths);
    loop {
        if let Err(e) = test(cli, a) {
            eprintln!("miniestro: {e:#}");
        }
        println!(
            "watching {} for changes (Ctrl-C to stop)",
            a.paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let now = miniestro::workspace::snapshot(&a.paths);
            if now != seen {
                seen = now;
                break;
            }
        }
    }
}

fn test(cli: &Cli, a: &TestArgs) -> Result<u8> {
    // The whole run: connecting, installing and closing are time a user waits for.
    let started = std::time::Instant::now();
    let mut paths = a.paths.clone();
    if a.failed {
        if !paths.is_empty() {
            bail!("--failed reruns the flows of the last run: leave the paths out");
        }
        // One folder for every run, not this run's timestamped debug folder.
        paths = miniestro::report::load_failed(&miniestro::report::home_dir())
            .map_err(|e| anyhow!("{e}"))?
            .into_iter()
            .map(PathBuf::from)
            .collect();
    }
    if paths.is_empty() {
        bail!("give flow files or folders to run");
    }
    // Looked up once: collect takes what was found here.
    let stats: Vec<_> = paths.iter().map(|p| std::fs::metadata(p).ok()).collect();
    if let Some((p, _)) = paths.iter().zip(&stats).find(|(_, m)| m.is_none()) {
        bail!("{} does not exist", p.display());
    }
    for apk in &a.app_file {
        if !apk.is_file() {
            bail!("--app-file {}: no such file", apk.display());
        }
    }
    if a.analyze {
        bail!("--analyze (Maestro's AI analysis) is not supported");
    }
    let mut sel = collect_stated(
        &paths,
        &stats,
        &a.include_tags,
        &a.exclude_tags,
        a.config.as_deref(),
    )?;
    if sel.flows.is_empty() {
        bail!("no flows to run (check the paths and tags)");
    }
    let mut env = Vec::new();
    if let Some(f) = &a.env_file {
        let text =
            std::fs::read_to_string(f).map_err(|e| anyhow!("--env-file {}: {e}", f.display()))?;
        env = miniestro::envfile::parse_env_file(&text)
            .map_err(|e| anyhow!("--env-file {}: {e}", f.display()))?;
    }
    for kv in &a.env {
        let (k, v) = kv
            .split_once('=')
            .ok_or_else(|| anyhow!("-e takes KEY=VALUE, not {kv}"))?;
        env.retain(|(e, _)| e != k);
        env.push((k.to_string(), v.to_string()));
    }
    // MAESTRO_* variables from the shell reach flows, as in Maestro.
    for (k, v) in std::env::vars() {
        if k.starts_with("MAESTRO_") && !env.iter().any(|(e, _)| *e == k) {
            env.push((k, v));
        }
    }
    let shards = a.shard_split.or(a.shard_all).unwrap_or(1);
    // A shard of 0 devices takes() the list empty: a run of nothing, which still passes.
    if shards == 0 {
        bail!("--shard-split and --shard-all take a number of devices, 1 or more");
    }
    let serials = pick_devices(cli, shards)?;
    let serials: Vec<String> = serials.into_iter().take(shards).collect();
    // Each device's installs at once with the others' (they are apart); all done before a flow.
    // No --app-file (most runs): no thread per device to start and join.
    if !a.app_file.is_empty() && cli.platform == "web" {
        bail!("--app-file installs an app on a phone; on the web a flow's url: is its app");
    }
    if !a.app_file.is_empty() {
        std::thread::scope(|s| {
            let installs: Vec<_> = serials
                .iter()
                .map(|serial| {
                    s.spawn(move || -> Result<()> {
                        for app in &a.app_file {
                            if cli.platform == "ios" {
                                ios::install(serial, app)
                                    .map_err(|e| anyhow!("--app-file {}: {e}", app.display()))?;
                            } else {
                                // -r keeps the app's data, -t allows test builds.
                                miniestro::android::Adb::new(serial)
                                    .run(&["install", "-r", "-t", &app.to_string_lossy()])
                                    .map_err(|e| anyhow!("--app-file {}: {e}", app.display()))?;
                            }
                        }
                        Ok(())
                    })
                })
                .collect();
            installs.into_iter().try_for_each(|h| {
                h.join()
                    .map_err(|_| anyhow!("installing an --app-file panicked"))?
            })
        })?;
    }
    let output_root = a
        .debug_output
        .clone()
        .or(sel.test_output_dir.clone())
        .unwrap_or_else(default_output_dir);
    let mut opts = RunOptions {
        env,
        video: a.video,
        fast_animations: !a.keep_animations,
        update_screenshots: a.update_screenshots,
        ..Default::default()
    }
    .with_slow_mo(a.slow_mo, sel.slow_mo);
    if let Some(ms) = a.find_timeout {
        opts.lookup_timeout = Duration::from_millis(ms);
        opts.optional_lookup_timeout = opts.lookup_timeout.min(opts.optional_lookup_timeout);
    }
    let ui = Arc::new(Ui {
        ansi: !a.no_ansi
            && std::env::var_os("NO_COLOR").is_none()
            && std::env::var_os("CI").is_none(),
    });

    let reports = if serials.len() == 1 {
        run_on_device(
            &cli.platform,
            &serials[0],
            None,
            flows_queue(std::mem::take(&mut sel.flows), a.shard_all.is_some(), 1).remove(0),
            &opts,
            &output_root,
            a.keep_animations,
            &ui,
            sel.continue_on_failure,
            a.retries,
        )?
    } else {
        let queues = flows_queue(
            std::mem::take(&mut sel.flows),
            a.shard_all.is_some(),
            serials.len(),
        );
        let mut handles = Vec::new();
        for (n, (serial, queue)) in serials.iter().cloned().zip(queues).enumerate() {
            let (opts, root, ui) = (
                opts.clone(),
                output_root.join(format!("shard-{}", n + 1)),
                ui.clone(),
            );
            let keep = a.keep_animations;
            let cont = sel.continue_on_failure;
            let retries = a.retries;
            let platform = cli.platform.clone();
            handles.push(std::thread::spawn(move || {
                run_on_device(
                    &platform,
                    &serial,
                    Some(n + 1),
                    queue,
                    &opts,
                    &root,
                    keep,
                    &ui,
                    cont,
                    retries,
                )
            }));
        }
        let mut all = Vec::new();
        for h in handles {
            all.extend(h.join().map_err(|_| anyhow!("a shard crashed"))??);
        }
        all
    };

    let suite = SuiteReport {
        name: a.test_suite_name.clone(),
        device: serials.join(","),
        wall: started.elapsed(),
        flows: reports,
    };
    let total = suite.flows.len();
    if total > 1 || a.format != "noop" {
        for f in &suite.flows {
            let mark = if f.status == FlowStatus::Passed {
                ui.paint("32", "[Passed]")
            } else {
                ui.paint("31", "[Failed]")
            };
            println!(
                "{mark} {} ({}){}",
                f.name,
                fmt_ms(f.duration),
                f.error
                    .as_ref()
                    .map(|e| format!(" ({e})"))
                    .unwrap_or_default()
            );
        }
    }
    let failed = suite.failed();
    println!(
        "{}",
        ui.paint(if failed == 0 { "32" } else { "31" }, &summary(&suite))
    );
    if failed > 0 {
        println!("Debug output: {}", output_root.display());
        println!("Rerun the failures: miniestro test --failed");
    }
    write_report(&suite, &a.format, a.output.as_deref())?;
    if let Err(e) = miniestro::report::save_failed(&miniestro::report::home_dir(), &suite.flows) {
        eprintln!("could not record the failed flows: {e}");
    }
    Ok(if failed == 0 { 0 } else { 1 })
}

/// The flows each device runs. With shard-split they share one queue (a device that finishes
/// early takes the next flow); with shard-all each device has all of them.
fn flows_queue(
    flows: Vec<Flow>,
    all: bool,
    devices: usize,
) -> Vec<Arc<Mutex<VecDeque<Arc<Flow>>>>> {
    // Shared, not cloned: a device's queue holds the same flows as the others'.
    let flows: Vec<Arc<Flow>> = flows.into_iter().map(Arc::new).collect();
    if all {
        (0..devices)
            .map(|_| Arc::new(Mutex::new(flows.iter().cloned().collect())))
            .collect()
    } else {
        let q = Arc::new(Mutex::new(flows.into_iter().collect::<VecDeque<_>>()));
        (0..devices).map(|_| q.clone()).collect()
    }
}

#[allow(clippy::too_many_arguments)]
fn run_on_device(
    platform: &str,
    serial: &str,
    shard: Option<usize>,
    queue: Arc<Mutex<VecDeque<Arc<Flow>>>>,
    opts: &RunOptions,
    output_root: &Path,
    keep_animations: bool,
    ui: &Arc<Ui>,
    continue_on_failure: bool,
    retries: u32,
) -> Result<Vec<FlowReport>> {
    // MINIESTRO_TIMINGS: how long the device took to connect and to close, on stderr (a flow's
    // own time leaves both out).
    let timings = std::env::var_os("MINIESTRO_TIMINGS").is_some();
    let started = std::time::Instant::now();
    let mut dev = connect(platform, serial, !keep_animations)?;
    let ready = std::time::Instant::now();
    if timings {
        eprintln!("timing: connect {} ms", started.elapsed().as_millis());
    }
    let mut reports = Vec::new();
    // A subflow every flow runs (a login) is parsed once on this device, not once a flow.
    let subflows = miniestro::runner::Subflows::default();
    // MINIESTRO_DEBUG: each flow's start and end and the close, timed from miniestro's start, on
    // stderr (with a launched Firefox's own steps, the run's time outside its flows, step by step).
    let steps = miniestro::phases::Trace::run();
    loop {
        let Some(flow) = queue.lock().unwrap().pop_front() else {
            break;
        };
        let name = miniestro::runner::flow_name(&flow);
        let dir = output_root.join(sanitize(&name));
        let mut o = opts.clone();
        o.output_dir = Some(dir.clone());
        if let Some(n) = shard {
            o.env.push(("MAESTRO_SHARD_ID".into(), n.to_string()));
            o.env
                .push(("MAESTRO_SHARD_INDEX".into(), (n - 1).to_string()));
        }
        let mut attempt = 0;
        let result = loop {
            println!(
                "{}",
                ui.paint(
                    "1",
                    &format!(
                        "{}> Flow {name}",
                        shard.map(|n| format!("[shard {n}] ")).unwrap_or_default()
                    )
                )
            );
            let ui2 = ui.clone();
            let result = {
                let mut runner =
                    Runner::new(dev.as_mut(), o.clone()).with_subflows(subflows.clone());
                runner.on_step = Some(Box::new(move |s| ui2.step(shard, s)));
                steps.mark(&format!("flow began ({name})"));
                let result = runner.run_flow(&flow);
                steps.mark(&format!("flow ended ({name})"));
                result
            };
            if result.status == FlowStatus::Passed || attempt >= retries {
                break result;
            }
            attempt += 1;
            println!(
                "{}",
                ui.paint("33", &format!("Retrying {name} ({attempt} of {retries})"))
            );
        };
        let failed = result.status == FlowStatus::Failed;
        let artifacts = if failed {
            save_failure(dev.as_mut(), &dir)
        } else {
            Vec::new()
        };
        reports.push(FlowReport {
            name: result.name,
            file: flow
                .path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            status: result.status,
            duration: result.duration,
            error: result.error,
            steps: result.steps,
            tags: flow.config.tags.clone(),
            attempts: attempt + 1,
            artifacts,
            properties: flow.config.properties.clone(),
        });
        if failed && !continue_on_failure {
            queue.lock().unwrap().clear();
        }
    }
    let closing = std::time::Instant::now();
    steps.mark("close began");
    let phases = dev.close();
    drop(dev);
    let closed_in = closing.elapsed();
    steps.mark("closed");
    if timings {
        eprintln!("timing: close {} ms", closed_in.as_millis());
    }
    // A browser miniestro launched: where the time outside the flows went (see phases.rs).
    if let Some(p) = phases {
        let prefix = shard.map(|n| format!("[shard {n}] ")).unwrap_or_default();
        for line in p
            .lines(miniestro::phases::process_start(), ready, closed_in)
            .lines()
        {
            println!("{prefix}{line}");
        }
    }
    Ok(reports)
}

/// A screenshot and the screen's nodes, to see what the flow saw when it failed.
fn save_failure(dev: &mut dyn Device, dir: &Path) -> Vec<String> {
    let _ = std::fs::create_dir_all(dir);
    let mut saved = Vec::new();
    if let Ok(png) = dev.screenshot() {
        let png_path = dir.join("failure.png");
        if std::fs::write(&png_path, png).is_ok() {
            saved.push(png_path.display().to_string());
        }
    }
    if let Ok(s) = dev.screen() {
        let lines: Vec<String> = s
            .elements
            .iter()
            .enumerate()
            .filter(|(i, e)| s.matchable(*i) && !(e.label().is_empty() && e.id.is_empty()))
            .map(|(_, e)| {
                format!(
                    "\"{}\" id={} bounds={} package={}",
                    e.label(),
                    e.id,
                    e.bounds,
                    e.package
                )
            })
            .collect();
        let screen_path = dir.join("screen.txt");
        if std::fs::write(&screen_path, lines.join("\n")).is_ok() {
            saved.push(screen_path.display().to_string());
        }
    }
    saved
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn default_output_dir() -> PathBuf {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    miniestro::report::home_dir()
        .join("tests")
        .join(timestamp(secs))
}

/// `yyyy-MM-dd_HHmmss` in UTC.
fn timestamp(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}_{:02}{:02}{:02}",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn write_report(s: &SuiteReport, format: &str, output: Option<&Path>) -> Result<()> {
    let (text, default) = match format {
        "noop" => return Ok(()),
        "allure" => {
            // --output is the results folder Allure reads.
            let dir = output
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("allure-results"));
            std::fs::create_dir_all(&dir)?;
            let ended = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis() as u64;
            for (name, text) in
                miniestro::report::allure(s, ended.saturating_sub(s.duration().as_millis() as u64))
            {
                std::fs::write(dir.join(name), text)?;
            }
            return Ok(());
        }
        "junit" => (miniestro::report::junit(s), "report.xml"),
        "html" | "html-detailed" => (miniestro::report::html(s), "report.html"),
        "json" => (miniestro::report::json(s), "report.json"),
        other => bail!("--format {other}: use junit, html, json, allure or noop"),
    };
    let path = output
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(default));
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, text)?;
    Ok(())
}

/// `--headed` and `--emulate`, where the browser is launched (`web::connect`) reads them.
fn set_launch_env(cli: &miniestro::args::Cli) {
    // SAFETY: main's first lines, before this process starts a thread, so no other thread is
    // reading the environment (edition 2024 is what made that the thing to say).
    unsafe {
        if cli.headed {
            std::env::set_var("MINIESTRO_HEADED", "1");
        }
        if let Some(phone) = &cli.emulate {
            std::env::set_var("MINIESTRO_EMULATE", phone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A headed run with an emulated phone names both where the browser launch reads them.
    #[test]
    fn a_headed_run_with_an_emulated_phone_sets_what_the_launch_reads() {
        let env = miniestro::testing::env_gate();
        let cli = miniestro::args::Cli {
            device: None,
            auto_start_emulator: false,
            start_emulator: None,
            platform: "web".into(),
            headed: true,
            emulate: Some("Pixel 7".into()),
            command: miniestro::args::Command::Devices,
        };
        set_launch_env(&cli);
        assert_eq!(std::env::var("MINIESTRO_HEADED").as_deref(), Ok("1"));
        assert_eq!(std::env::var("MINIESTRO_EMULATE").as_deref(), Ok("Pixel 7"));
        miniestro::testing::remove_env(&env, "MINIESTRO_HEADED");
        miniestro::testing::remove_env(&env, "MINIESTRO_EMULATE");
    }

    use std::net::{TcpListener, TcpStream};
    use std::sync::mpsc;
    use std::time::Instant;

    /// The session's socket: one connection's line read on a thread of its own, so a client
    /// that never sends one cannot hold up the client after it.
    #[test]
    fn a_client_that_says_nothing_cannot_hold_up_the_next_one() {
        let listener = TcpListener::bind(std::net::SocketAddr::from(([127, 0, 0, 1], 0))).unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            accept_session_reads(listener, "the-token".into(), tx, Duration::from_millis(400));
        });
        // The first client connects and says nothing at all.
        let _quiet = TcpStream::connect(std::net::SocketAddr::from(([127, 0, 0, 1], port)))
            .expect("a first connection");
        let mut loud =
            TcpStream::connect(std::net::SocketAddr::from(([127, 0, 0, 1], port))).unwrap();
        writeln!(loud, r#"{{"token":"the-token","op":"ping"}}"#).unwrap();
        let started = Instant::now();
        let (_, req) = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("the second client is answered while the first is silent");
        assert_eq!(req["op"], "ping");
        assert!(
            started.elapsed() < Duration::from_millis(400),
            "no waiting on the quiet one"
        );
        // The quiet one is dropped at its deadline rather than answered.
        assert!(rx.recv_timeout(Duration::from_millis(1500)).is_err());
    }

    #[test]
    fn a_line_that_names_another_token_is_dropped() {
        let listener = TcpListener::bind(std::net::SocketAddr::from(([127, 0, 0, 1], 0))).unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            accept_session_reads(listener, "the-token".into(), tx, Duration::from_secs(5));
        });
        let mut wrong =
            TcpStream::connect(std::net::SocketAddr::from(([127, 0, 0, 1], port))).unwrap();
        writeln!(wrong, r#"{{"token":"another-token","op":"look"}}"#).unwrap();
        assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
    }

    #[test]
    fn the_session_file_is_private_and_its_token_is_not_predictable() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("session.json");
        std::fs::write(&file, "{}").unwrap();
        let one = session_token().unwrap();
        let two = session_token().unwrap();
        assert_ne!(one, two);
        assert_eq!(one.len(), 32, "128 bits of it");
        assert!(one.chars().all(|c| c.is_ascii_hexdigit()));
        write_session_file(&file, 4242, &one).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "the token is for this user only");
        }
        let state: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(state["port"], 4242);
        assert_eq!(state["token"], one.as_str());
    }

    /// An apksim serial is taken as named (an apksim instance is not in adb's list) and the
    /// device connects to the control channel it names.
    #[test]
    fn an_apksim_serial_is_chosen_without_a_listing_and_connects() {
        let l = TcpListener::bind(std::net::SocketAddr::from(([127, 0, 0, 1], 0))).unwrap();
        let port = l.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut line = String::new();
            std::io::BufRead::read_line(&mut std::io::BufReader::new(&mut s), &mut line).unwrap();
            assert_eq!(line.trim_end(), "auth -");
            std::io::Write::write_all(&mut s, b"ok\r\n").unwrap();
        });
        let cli = miniestro::args::Cli {
            device: Some(format!("apksim:{port}")),
            auto_start_emulator: false,
            start_emulator: None,
            platform: "android".into(),
            headed: false,
            emulate: None,
            command: miniestro::args::Command::Devices,
        };
        assert_eq!(
            pick_devices(&cli, 1).unwrap(),
            vec![format!("apksim:{port}")]
        );
        let d = connect("android", &format!("apksim:{port}"), false).unwrap();
        assert_eq!(d.platform(), "apksim");
        server.join().unwrap();
    }

    /// MINIESTRO_DEVICE names a device the same way --device does.
    #[test]
    fn miniestro_device_env_names_an_apksim_instance() {
        let env = miniestro::testing::env_gate();
        // A process-wide env write: safe in a single-threaded test.
        unsafe { std::env::set_var("MINIESTRO_DEVICE", "apksim:7400") };
        let cli = miniestro::args::Cli {
            device: None,
            auto_start_emulator: false,
            start_emulator: None,
            platform: "android".into(),
            headed: false,
            emulate: None,
            command: miniestro::args::Command::Devices,
        };
        assert_eq!(pick_devices(&cli, 1).unwrap(), vec!["apksim:7400"]);
        miniestro::testing::remove_env(&env, "MINIESTRO_DEVICE");
    }

    #[test]
    fn an_apksim_serial_with_a_port_that_is_not_a_number_is_an_error() {
        let err = match connect("android", "apksim:seven", false) {
            Ok(_) => panic!("connect should have failed"),
            Err(e) => e.to_string(),
        };
        assert!(err.contains("is not a number"), "{err}");
    }
}

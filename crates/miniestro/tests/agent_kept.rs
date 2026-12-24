//! The agent a run leaves for the next: the per-serial record, the reuse, and the quiet exit.

use miniestro::agent::{read_frame, write_frame, AgentClient};
use miniestro::android::{
    kept_path, load_kept, local_port_for, reconnect_kept, save_kept, Adb, AndroidAgent, Display,
    KeptAgent, AGENT_HASH,
};
use miniestro::testing::{set_env, set_env_held};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// A stand-in agent on `port` (0 picks one): it answers `info` with a display and records
/// every request.
fn fake_agent_on(port: u16) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let l = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    thread::spawn(move || {
        for conn in l.incoming() {
            let Ok(mut s) = conn else { return };
            let log = log.clone();
            thread::spawn(move || {
                let _hello = read_frame(&mut s).unwrap();
                while let Ok(req) = read_frame(&mut s) {
                    log.lock().unwrap().push(req);
                    if write_frame(
                        &mut s,
                        &json!({"ok": true, "width": 1080, "height": 2400, "rotation": 0, "sdk": 34}),
                    )
                    .is_err()
                    {
                        return;
                    }
                }
            });
        }
    });
    (port, seen)
}

fn fake_agent() -> (u16, Arc<Mutex<Vec<Value>>>) {
    fake_agent_on(0)
}

/// A fake adb server: it accepts the agent's port forward, and the shell that starts the agent
/// says the listening line. Every request is recorded.
fn fake_adb() -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    thread::spawn(move || {
        for conn in l.incoming() {
            let Ok(mut s) = conn else { return };
            let log = log.clone();
            thread::spawn(move || loop {
                let mut len = [0u8; 4];
                if s.read_exact(&mut len).is_err() {
                    return;
                }
                let n = usize::from_str_radix(std::str::from_utf8(&len).unwrap(), 16).unwrap();
                let mut req = vec![0u8; n];
                if s.read_exact(&mut req).is_err() {
                    return;
                }
                let req = String::from_utf8_lossy(&req).to_string();
                log.lock().unwrap().push(req.clone());
                if req.starts_with("host-serial:") && req.contains(":forward:") {
                    let _ = s.write_all(b"OKAYOKAY");
                } else if req.starts_with("host:transport:") {
                    let _ = s.write_all(b"OKAY");
                } else if let Some(script) = req.strip_prefix("shell:") {
                    let _ = s.write_all(b"OKAY");
                    if script.contains("app_process") {
                        let _ = s.write_all(
                            b"listening on 127.0.0.1:7999 {\"width\":1080,\"height\":2400,\"rotation\":0,\"sdk\":34}\n",
                        );
                        // The shell the agent runs in stays open, as on a device.
                        let _ = std::io::copy(&mut s, &mut std::io::sink());
                    }
                    return;
                }
            });
        }
    });
    (port, seen)
}

#[test]
fn a_kept_agent_is_written_and_read_back_per_serial() {
    let root = std::env::temp_dir().join(format!("miniestro-kept-{}", std::process::id()));
    let kept = KeptAgent {
        port: 20001,
        token: "ab".repeat(16),
        agent_hash: AGENT_HASH.into(),
    };
    save_kept(&root, "serial-one", &kept).unwrap();
    assert_eq!(load_kept(&root, "serial-one"), Some(kept));
    assert_eq!(
        load_kept(&root, "serial-two"),
        None,
        "one record per serial"
    );
    assert_ne!(
        kept_path(&root, "serial-one"),
        kept_path(&root, "serial-two")
    );
    assert_ne!(
        kept_path(&root, "serial-1-2"),
        kept_path(&root, "serial-12"),
        "the serial hash keeps two serials apart"
    );
    std::fs::write(kept_path(&root, "serial-one"), "not json").unwrap();
    assert_eq!(
        load_kept(&root, "serial-one"),
        None,
        "a broken record is none"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_start_reuses_the_agent_the_last_run_left() {
    let root = std::env::temp_dir().join(format!("miniestro-kept-reuse-{}", std::process::id()));
    let (port, seen) = fake_agent();
    let home = root.join("home");
    let _env = set_env("HOME", &home);
    save_kept(
        &home.join(".miniestro"),
        "kept-serial",
        &KeptAgent {
            port,
            token: "0123456789abcdef".into(),
            agent_hash: AGENT_HASH.into(),
        },
    )
    .unwrap();
    let adb = Adb::new("kept-serial");
    let mut agent = AndroidAgent::start(&adb).expect("the kept agent answers");
    agent.client().ping().unwrap();
    let ops: Vec<String> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|r| r["op"].as_str().unwrap_or("").to_string())
        .collect();
    assert_eq!(ops[0], "info", "the kept agent was reached, not started");
    assert_eq!(agent.display().width, 1080);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_kept_agent_of_another_build_or_one_gone_is_not_reused() {
    let root = std::env::temp_dir().join(format!("miniestro-kept-stale-{}", std::process::id()));
    let (port, _seen) = fake_agent();
    let adb = Adb::new("stale-serial");
    assert!(reconnect_kept(&adb, &root).is_none(), "no record, no agent");
    save_kept(
        &root,
        "stale-serial",
        &KeptAgent {
            port,
            token: "0123456789abcdef".into(),
            agent_hash: "another-build".into(),
        },
    )
    .unwrap();
    assert!(
        reconnect_kept(&adb, &root).is_none(),
        "another build's agent is started afresh"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn dropping_an_agent_leaves_it_running_for_the_next_run() {
    let (port, seen) = fake_agent();
    let addr = ([127, 0, 0, 1], port).into();
    let agent =
        AndroidAgent::stand_in(AgentClient::connect(addr, "t").unwrap(), Display::default());
    drop(agent);
    thread::sleep(Duration::from_millis(100));
    assert!(
        seen.lock().unwrap().iter().all(|r| r["op"] != "quit"),
        "drop sent quit: {:?}",
        seen.lock().unwrap()
    );
}

/// A serial whose local agent port is free, and that port.
fn free_serial_port() -> (String, u16) {
    for i in 0..100 {
        let serial = format!("fresh-serial-{i}");
        let port = local_port_for(&serial);
        if let Ok(l) = TcpListener::bind(("127.0.0.1", port)) {
            drop(l);
            return (serial, port);
        }
    }
    panic!("no free agent port");
}

#[test]
fn a_fresh_start_records_its_agent_and_the_next_start_reuses_it() {
    let root = std::env::temp_dir().join(format!("miniestro-kept-fresh-{}", std::process::id()));
    let home = root.join("home");
    let (serial, port) = free_serial_port();
    let (_agent_port, _agent_seen) = fake_agent_on(port);
    let (adb_port, seen) = fake_adb();
    let env = set_env("HOME", &home);
    set_env_held(&env, "ANDROID_ADB_SERVER_PORT", adb_port.to_string());
    let adb = Adb::new(&serial);
    let mut first = AndroidAgent::start_with(&adb, true).expect("a fresh start");
    first.client().ping().unwrap();
    let kept = load_kept(&home.join(".miniestro"), &serial).expect("the start recorded its agent");
    assert_eq!(kept.port, port);
    assert_eq!(kept.agent_hash, AGENT_HASH);
    let shells = |needle: &str| {
        seen.lock()
            .unwrap()
            .iter()
            .filter(|r| r.starts_with("shell:") && r.contains(needle))
            .count()
    };
    assert_eq!(
        shells("app_process"),
        1,
        "the fresh start ran the start shell"
    );
    drop(first);
    let mut second = AndroidAgent::start_with(&adb, true).expect("the next start reuses it");
    second.client().ping().unwrap();
    assert_eq!(
        shells("app_process"),
        1,
        "the next start reused the agent without starting one"
    );
    assert_eq!(
        shells("window_animation_scale"),
        2,
        "the reused agent's animations were checked again"
    );
    drop(second);
    let _ = std::fs::remove_dir_all(&root);
}

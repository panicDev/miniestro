//! The apksim control channel (`--control PORT`), against a fake server.

use miniestro::apksim::ApksimDevice;
use miniestro::device::{Device, Key, LaunchOptions, SwipeEnd};
use miniestro::screen::{
    CHECKABLE, CHECKED, CLICKABLE, EDITABLE, LONG_CLICKABLE, PASSWORD, SCROLLABLE, VISIBLE,
};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

/// A fake apksim control channel: each connection answers one line per line it reads, from
/// `script` in order (an empty reply is an empty line). Lines that name a screenshot file get
/// that file written. Returns its port and the lines it saw.
fn fake_control(
    script: Vec<&'static str>,
    connections: usize,
) -> (u16, std::thread::JoinHandle<Vec<String>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let h = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for _ in 0..connections {
            let (mut s, _) = l.accept().unwrap();
            for reply in &script {
                let mut line = Vec::new();
                let mut byte = [0u8; 1];
                while !line.ends_with(b"\n") {
                    if s.read(&mut byte).unwrap_or(0) == 0 {
                        break;
                    }
                    line.push(byte[0]);
                }
                let line = String::from_utf8_lossy(&line).trim_end().to_string();
                if line.is_empty() {
                    break;
                }
                seen.push(line.clone());
                if let Some(path) = line.strip_prefix("shot ") {
                    std::fs::write(path, b"PNGDATA").unwrap();
                }
                // The \u{0} entry is no reply: the server half-closes, so the client's next
                // read is a clean EOF no matter how the write raced.
                if *reply == "\u{0}" {
                    let _ = s.shutdown(std::net::Shutdown::Write);
                    continue;
                }
                s.write_all(format!("{reply}\r\n").as_bytes()).unwrap();
            }
        }
        seen
    });
    (port, h)
}

/// A `nodes tree` body (Nodes.java): records end in \u{1e}, fields are tabs — depth, class,
/// id, flags, l,t,r,b, text, desc, hint. Derived from the upstream source's writer, no
/// instance being available here.
const TREE: &str = concat!(
    "0\tandroid.widget.Button\tcom.example:id/send\tclv\t700,1600,800,1700\tSend\t\t\u{1e}",
    "1\tandroid.widget.EditText\t\tev\t0,0,822,1782\t\tEmail\tyou@example.com\t\u{1e}",
);

fn connect(script: Vec<&'static str>) -> (u16, std::thread::JoinHandle<Vec<String>>, ApksimDevice) {
    let (port, server) = fake_control(script, 1);
    let d = ApksimDevice::connect(port).unwrap();
    (port, server, d)
}

#[test]
fn connect_handshakes_with_auth() {
    let (_, server, _d) = connect(vec!["ok"]);
    assert_eq!(server.join().unwrap(), vec!["auth -"]);
}

#[test]
fn connect_surfaces_the_servers_refusal() {
    let (port, server) = fake_control(
        vec!["error: this control channel wants `auth TOKEN` first (--control-token-file)"],
        1,
    );
    let err = match ApksimDevice::connect(port) {
        Ok(_) => panic!("connect should have failed"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("--control-token-file"), "{err}");
    server.join().unwrap();
}

#[test]
fn tap_sends_tap_x_y() {
    let (_, server, mut d) = connect(vec!["ok", "ok"]);
    d.tap(100, 200).unwrap();
    assert_eq!(server.join().unwrap(), vec!["auth -", "tap 100 200"]);
}

#[test]
fn long_press_is_a_drag_in_place() {
    let (_, server, mut d) = connect(vec!["ok", "ok"]);
    d.long_press(10, 20, 900).unwrap();
    assert_eq!(
        server.join().unwrap(),
        vec!["auth -", "drag 10 20 10 20 900"]
    );
}

#[test]
fn swipe_maps_fling_to_swipe_and_the_rest_to_drag() {
    let (_, server, mut d) = connect(vec!["ok"; 3]);
    d.swipe((1, 2), (3, 4), 250, SwipeEnd::Fling).unwrap();
    d.swipe((1, 2), (3, 4), 250, SwipeEnd::Still).unwrap();
    drop(d);
    assert_eq!(
        server.join().unwrap(),
        vec!["auth -", "swipe 1 2 3 4 250", "drag 1 2 3 4 250"]
    );
}

#[test]
fn press_key_uses_android_keycode_names() {
    let (_, server, mut d) = connect(vec!["ok"; 7]);
    d.press_key(Key::Enter).unwrap();
    d.press_key(Key::Backspace).unwrap();
    d.press_key(Key::VolumeUp).unwrap();
    d.press_key(Key::MediaFastForward).unwrap();
    d.press_key(Key::DpadCenter).unwrap();
    d.press_key(Key::Escape).unwrap();
    assert_eq!(
        server.join().unwrap(),
        vec![
            "auth -",
            "key ENTER",
            "key DEL",
            "key VOLUME_UP",
            "key MEDIA_FAST_FORWARD",
            "key DPAD_CENTER",
            "key ESCAPE",
        ]
    );
}

#[test]
fn input_text_types_base64() {
    // base64("héllo") = "aMOpbGxv"; `type` collapses whitespace, so arbitrary text goes over
    // `type64` (Host.java).
    let (_, server, mut d) = connect(vec!["ok", "ok"]);
    d.input_text("héllo").unwrap();
    assert_eq!(server.join().unwrap(), vec!["auth -", "type64 aMOpbGxv"]);
}

#[test]
fn erase_text_is_repeated_del_keys() {
    let (_, server, mut d) = connect(vec!["ok", "ok"]);
    d.erase_text(3).unwrap();
    assert_eq!(server.join().unwrap(), vec!["auth -", "key DEL 3"]);
}

#[test]
fn screen_parses_the_nodes_tree() {
    let (_, server, mut d) = connect(vec!["ok", TREE]);
    let s = d.screen().unwrap();
    assert_eq!(s.elements.len(), 2);
    let send = &s.elements[0];
    assert_eq!(send.class.as_ref(), "android.widget.Button");
    assert_eq!(send.id, "com.example:id/send");
    assert_eq!(send.text, "Send");
    assert_eq!(send.bounds.left, 700);
    assert_eq!(send.bounds.bottom, 1700);
    assert_eq!(send.depth, 0);
    assert!(send.has(CLICKABLE | LONG_CLICKABLE | VISIBLE));
    assert!(!send.has(EDITABLE));
    let field = &s.elements[1];
    assert_eq!(field.hint, "you@example.com");
    assert_eq!(field.desc, "Email");
    assert!(field.has(EDITABLE | VISIBLE));
    assert!(!field.has(CLICKABLE | CHECKABLE | CHECKED | SCROLLABLE | PASSWORD));
    // The tree covers the window, so its bounds' union is the screen's size.
    assert_eq!(s.width, 822);
    assert_eq!(s.height, 1782);
    assert_eq!(server.join().unwrap(), vec!["auth -", "nodes tree"]);
}

#[test]
fn an_empty_tree_is_an_empty_screen() {
    // `nodes tree` with no activity answers an empty line (Host.java).
    let (_, server, mut d) = connect(vec!["ok", ""]);
    let s = d.screen().unwrap();
    assert_eq!(s.elements.len(), 0);
    server.join().unwrap();
}

#[test]
fn settle_sends_max_then_quiet_and_compares_the_trees() {
    let (_, server, mut d) = connect(vec!["ok", TREE, "settled in 12 ms", TREE]);
    let r = d
        .settle(Duration::from_millis(200), Duration::from_secs(5))
        .unwrap();
    assert!(!r.changed);
    assert!(!r.timed_out);
    assert_eq!(
        server.join().unwrap(),
        vec!["auth -", "nodes tree", "settle 5000 200", "nodes tree",]
    );
}

#[test]
fn settle_reports_a_changed_tree() {
    let sent: &'static str = Box::leak(TREE.replace("Send", "Sent").into_boxed_str());
    let (_, server, mut d) = connect(vec!["ok", TREE, "settled in 30 ms", sent]);
    let r = d
        .settle(Duration::from_millis(200), Duration::from_secs(5))
        .unwrap();
    assert!(r.changed);
    assert!(!r.timed_out);
    server.join().unwrap();
}

#[test]
fn settle_reports_a_timeout() {
    let (_, server, mut d) = connect(vec![
        "ok",
        TREE,
        "error: not settled after 5000 ms: a frame was drawn",
        TREE,
    ]);
    let r = d
        .settle(Duration::from_millis(200), Duration::from_secs(5))
        .unwrap();
    assert!(r.timed_out);
    server.join().unwrap();
}

#[test]
fn launch_app_grants_permissions_then_restarts() {
    // The launch ends in a settle (nodes tree, settle, nodes tree).
    let (_, server, mut d) = connect(vec!["ok", "ok", "ok", "ok", TREE, "settled in 5 ms", TREE]);
    let o = LaunchOptions {
        permissions: vec![
            ("android.permission.CAMERA".into(), "allow".into()),
            ("android.permission.RECORD_AUDIO".into(), "deny".into()),
        ],
        ..Default::default()
    };
    d.launch_app("com.example", &o).unwrap();
    assert_eq!(
        server.join().unwrap(),
        vec![
            "auth -",
            "permission grant android.permission.CAMERA",
            "permission revoke android.permission.RECORD_AUDIO",
            "restart",
            "nodes tree",
            "settle 5000 200",
            "nodes tree",
        ]
    );
}

#[test]
fn launch_app_with_a_denied_permission_value_is_an_error() {
    let (_, server, mut d) = connect(vec!["ok", "ok"]);
    let o = LaunchOptions {
        permissions: vec![("android.permission.CAMERA".into(), "sometimes".into())],
        ..Default::default()
    };
    let err = d.launch_app("com.example", &o).unwrap_err().to_string();
    assert!(err.contains("not allow, deny or unset"), "{err}");
    drop(d);
    server.join().unwrap();
}

#[test]
fn stop_app_goes_home() {
    let (_, server, mut d) = connect(vec!["ok", "ok"]);
    d.stop_app("com.example").unwrap();
    assert_eq!(server.join().unwrap(), vec!["auth -", "home"]);
}

#[test]
fn clear_state_has_no_control_channel_command() {
    let (_, server, mut d) = connect(vec!["ok"]);
    let err = d.clear_state("com.example").unwrap_err().to_string();
    assert!(err.contains("ctl.py erase"), "{err}");
    server.join().unwrap();
}

#[test]
fn screenshot_shots_a_file_and_reads_it_back() {
    let (_, server, mut d) = connect(vec!["ok", "ok"]);
    let png = d.screenshot().unwrap();
    assert_eq!(png, b"PNGDATA");
    assert_eq!(
        server
            .join()
            .unwrap()
            .iter()
            .filter(|l| l.starts_with("shot "))
            .count(),
        1
    );
}

#[test]
fn set_dark_mode_appears() {
    let (_, server, mut d) = connect(vec!["ok", "ok", "ok", "ok"]);
    d.set_dark_mode(Some(true)).unwrap();
    d.set_dark_mode(Some(false)).unwrap();
    d.set_dark_mode(None).unwrap();
    assert_eq!(
        server.join().unwrap(),
        vec![
            "auth -",
            "appearance dark",
            "appearance light",
            "appearance toggle"
        ]
    );
}

#[test]
fn the_platform_is_named_and_mark_is_a_no_op() {
    let (_, server, mut d) = connect(vec!["ok"]);
    assert_eq!(d.platform(), "apksim");
    d.mark().unwrap();
    assert_eq!(server.join().unwrap(), vec!["auth -"]);
}

#[test]
fn a_failing_command_is_an_error_with_the_servers_text() {
    let (_, server, mut d) = connect(vec!["ok", "error: no activity"]);
    let err = d.stop_app("com.example").unwrap_err().to_string();
    assert!(err.contains("no activity"), "{err}");
    server.join().unwrap();
}

#[test]
fn connect_to_a_dead_port_is_an_error() {
    // Take a port, then give it back: nothing is listening there.
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    drop(l);
    let err = match ApksimDevice::connect(port) {
        Ok(_) => panic!("connect should have failed"),
        Err(e) => e.to_string(),
    };
    assert!(
        err.contains("cannot reach the apksim control channel"),
        "{err}"
    );
}

#[test]
fn connect_refuses_a_first_line_that_is_not_ok_or_an_error() {
    // Control.java `admit`: a command connection's first reply that is neither `ok` nor an
    // error means the instance wants something we do not speak.
    let (port, server) = fake_control(vec!["refused"], 1);
    let err = match ApksimDevice::connect(port) {
        Ok(_) => panic!("connect should have failed"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("refused us: refused"), "{err}");
    server.join().unwrap();
}

#[test]
fn a_channel_that_closes_between_commands_is_an_error() {
    // The script answers the handshake, then half-closes: the next command writes into a
    // channel nobody answers and reads EOF.
    let (_, server, mut d) = connect(vec!["ok", "\u{0}"]);
    let err = d.screen().unwrap_err().to_string();
    assert!(err.contains("closed the connection"), "{err}");
    assert_eq!(server.join().unwrap(), vec!["auth -", "nodes tree"]);
}

#[test]
fn a_write_to_a_gone_channel_is_an_error() {
    // A payload bigger than the socket buffer cannot be written to a closed channel.
    let (_, server, mut d) = connect(vec!["ok"]);
    let big = "x".repeat(1024 * 1024);
    let err = d.input_text(&big).unwrap_err().to_string();
    assert!(err.contains("went away"), "{err}");
    server.join().unwrap();
}

#[test]
fn the_tree_parser_reads_flags_bounds_and_size() {
    let (els, w, h) = miniestro::apksim::parse_tree(concat!(
        // checkbox: every flag letter, disabled, with the two letters that name no flag.
        "0\tandroid.widget.CheckBox\tcb\tkKsfpdtv\t10,20,30,40\ttext\tdesc\thint\t\u{1e}",
        // no flags at all (so it counts as enabled), garbage bounds, unparsable depth.
        "x\tandroid.widget.View\t\t\tbad,bounds,here\t\t\t\u{1e}",
        // a click switch, enabled.
        "2\tandroid.widget.Switch\t\tcl\t5,5,50,50\t\t\t\u{1e}",
    ));
    assert_eq!(els.len(), 3);
    let cb = &els[0];
    assert!(cb.has(CHECKABLE | CHECKED | SCROLLABLE | PASSWORD | VISIBLE));
    assert!(!cb.has(miniestro::screen::ENABLED | CLICKABLE));
    assert_eq!(
        (cb.text.as_str(), cb.desc.as_str(), cb.hint.as_str()),
        ("text", "desc", "hint")
    );
    assert_eq!(els[1].depth, 0); // "x" is not a depth
    assert_eq!(els[1].bounds.right, 0); // unparsable bounds are zeroed
    let sw = &els[2];
    assert!(sw.has(CLICKABLE | LONG_CLICKABLE | miniestro::screen::ENABLED));
    assert_eq!(sw.depth, 2);
    // The union of the bounds is the size: 0..50 in both axes (the garbage bounds are 0).
    assert_eq!((w, h), (50, 50));
    // Records too short to be a node are skipped, and nothing means no size.
    let (els, w, h) = miniestro::apksim::parse_tree("0\tClass\tid\tc\t1,2,3,4\u{1e}");
    assert_eq!((els.len(), w, h), (0, 0, 0));
}

#[test]
fn every_key_maps_to_its_keycode_name() {
    let cases = [
        (Key::Back, "BACK"),
        (Key::Home, "HOME"),
        (Key::Lock, "POWER"),
        (Key::Power, "POWER"),
        (Key::Tab, "TAB"),
        (Key::Space, "SPACE"),
        (Key::Menu, "MENU"),
        (Key::Search, "SEARCH"),
        (Key::VolumeDown, "VOLUME_DOWN"),
        (Key::Camera, "CAMERA"),
        (Key::DpadUp, "DPAD_UP"),
        (Key::DpadDown, "DPAD_DOWN"),
        (Key::DpadLeft, "DPAD_LEFT"),
        (Key::DpadRight, "DPAD_RIGHT"),
        (Key::MediaPlayPause, "MEDIA_PLAY_PAUSE"),
        (Key::MediaStop, "MEDIA_STOP"),
        (Key::MediaNext, "MEDIA_NEXT"),
        (Key::MediaPrevious, "MEDIA_PREVIOUS"),
        (Key::MediaRewind, "MEDIA_REWIND"),
    ];
    let (_, server, mut d) = connect(vec!["ok"; cases.len() + 1]);
    for (k, _) in &cases {
        d.press_key(*k).unwrap();
    }
    let seen = server.join().unwrap();
    assert_eq!(seen[0], "auth -");
    for (i, (_, name)) in cases.iter().enumerate() {
        assert_eq!(seen[i + 1], format!("key {name}"));
    }
}

#[test]
fn screen_rect_comes_from_the_tree_and_is_cached() {
    let (_, server, mut d) = connect(vec!["ok", TREE]);
    let r = d.screen_rect().unwrap();
    assert_eq!((r.left, r.top, r.right, r.bottom), (0, 0, 822, 1782));
    // The second call uses the cached size and does not ask again: the script's second TREE
    // goes unused and the server closes.
    let r = d.screen_rect().unwrap();
    assert_eq!(r.right, 822);
    assert_eq!(server.join().unwrap(), vec!["auth -", "nodes tree"]);
}

#[test]
fn a_settle_that_fails_is_an_error() {
    let (_, server, mut d) = connect(vec!["ok", TREE, "error: boom"]);
    let err = d
        .settle(Duration::from_millis(200), Duration::from_secs(5))
        .unwrap_err()
        .to_string();
    assert!(err.contains("boom"), "{err}");
    server.join().unwrap();
}

#[test]
fn launch_app_refuses_what_apksim_cannot_do() {
    let (_, server, mut d) = connect(vec!["ok"]);
    let o = LaunchOptions {
        clear_keychain: true,
        ..Default::default()
    };
    let err = d.launch_app("com.example", &o).unwrap_err().to_string();
    assert!(err.contains("no keychain"), "{err}");
    let o = LaunchOptions {
        permissions: vec![("all".into(), "allow".into())],
        ..Default::default()
    };
    let err = d.launch_app("com.example", &o).unwrap_err().to_string();
    assert!(err.contains("name them one by one"), "{err}");
    drop(d);
    server.join().unwrap();
}

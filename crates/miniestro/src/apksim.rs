//! An apksim instance as a device: the TCP control channel `apksim --control PORT` opens
//! (docs/internals/control-commands.md; the ground truth is the source at tag v0.104.0,
//! runtime/src/main/java/dev/apksim/{Control,Host,DeviceControls,Nodes}.java). One instance
//! is one app, loopback-only, no auth token: `MINIESTRO_DEVICE=apksim:PORT` or
//! `--device apksim:PORT` names it.

use crate::device::{Device, Key, LaunchOptions, Settled, SwipeEnd};
use crate::screen::{
    Element, Rect, ScreenTree, CHECKABLE, CHECKED, CLICKABLE, EDITABLE, LONG_CLICKABLE, PASSWORD,
    SCROLLABLE, VISIBLE,
};
use anyhow::{anyhow, bail, Result};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

/// How long a reply may take: `settle MAX_MS` is answered only once the UI went quiet or
/// gave up, so a flow's own timeout budget sits on top of this.
const READ_TIMEOUT: Duration = Duration::from_secs(600);

/// A running apksim instance, one control connection.
pub struct ApksimDevice {
    port: u16,
    w: TcpStream,
    r: BufReader<TcpStream>,
    size: (i32, i32),
}

impl ApksimDevice {
    /// Connects to the instance's control channel on 127.0.0.1:port. The channel takes no
    /// token from us, so the handshake is `auth -` (Control.java `admit`: with no token
    /// configured, `auth ...` answers `ok` and any other first line is taken as a command —
    /// a wrong port answering HTTP is refused instead of misread).
    pub fn connect(port: u16) -> Result<ApksimDevice> {
        let s = TcpStream::connect(("127.0.0.1", port)).map_err(|e| {
            anyhow!("cannot reach the apksim control channel on 127.0.0.1:{port}: {e}")
        })?;
        s.set_nodelay(true).ok();
        s.set_read_timeout(Some(READ_TIMEOUT)).ok();
        let r = s.try_clone().map_err(|e| anyhow!("apksim: {e}"))?;
        let mut d = ApksimDevice {
            port,
            w: s,
            r: BufReader::new(r),
            size: (0, 0),
        };
        let hello = d.cmd("auth -")?;
        if hello != "ok" {
            bail!("the apksim control channel on port {port} refused us: {hello}");
        }
        Ok(d)
    }

    /// One command, its one reply line (Control.java `serve`: a command connection is never
    /// pushed to; a failing command answers `error: ...` and the connection stays).
    fn cmd(&mut self, line: &str) -> Result<String> {
        self.w
            .write_all(line.as_bytes())
            .and_then(|_| self.w.write_all(b"\n"))
            .and_then(|_| self.w.flush())
            .map_err(|e| {
                anyhow!(
                    "the apksim control channel on port {} went away: {e}",
                    self.port
                )
            })?;
        let mut reply = String::new();
        let n = self.r.read_line(&mut reply).map_err(|e| {
            anyhow!(
                "the apksim control channel on port {} went away: {e}",
                self.port
            )
        })?;
        if n == 0 {
            bail!(
                "the apksim control channel on port {} closed the connection",
                self.port
            );
        }
        let reply = reply.trim_end();
        if let Some(e) = reply.strip_prefix("error: ") {
            bail!("{e}");
        }
        Ok(reply.to_string())
    }

    /// The screen as `nodes tree` reports it, and its size (the tree covers the window, so
    /// the records' bounds' union is the window's size — the control channel names no other).
    fn read_screen(&mut self) -> Result<ScreenTree> {
        let (elements, width, height) = parse_tree(&self.cmd("nodes tree")?);
        self.size = (width, height);
        Ok(ScreenTree::new(elements, width, height))
    }
}

/// `nodes tree` (Nodes.java `tree`): records end in \u{1e}, fields are tabs — depth, class,
/// resource id, flags (c l e k K s f p d v t), l,t,r,b, text, desc, hint. Returns the
/// elements and the bounds' union (the screen's size).
pub fn parse_tree(body: &str) -> (Vec<Element>, i32, i32) {
    let mut elements = Vec::new();
    let (mut l0, mut t0, mut r0, mut b0) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for rec in body.split('\u{1e}') {
        let f: Vec<&str> = rec.split('\t').collect();
        if f.len() < 8 {
            continue;
        }
        let mut b = f[4].split(',');
        let (mut bl, mut bt, mut br, mut bb) = (0, 0, 0, 0);
        if let (Some(l), Some(t), Some(r), Some(bt_)) = (b.next(), b.next(), b.next(), b.next()) {
            if let (Ok(l), Ok(t), Ok(r), Ok(bt2)) = (l.parse(), t.parse(), r.parse(), bt_.parse()) {
                bl = l;
                bt = t;
                br = r;
                bb = bt2;
            }
        }
        l0 = l0.min(bl);
        t0 = t0.min(bt);
        r0 = r0.max(br);
        b0 = b0.max(bb);
        let mut flags = 0u32;
        for c in f[3].chars() {
            flags |= match c {
                'c' => CLICKABLE,
                'l' => LONG_CLICKABLE,
                'e' => EDITABLE,
                'k' => CHECKABLE,
                'K' => CHECKED,
                's' => SCROLLABLE,
                'p' => PASSWORD,
                // 'd' is disabled: every other device leaves ENABLED off only when it knows
                // better, so a node not marked disabled is enabled.
                'v' => VISIBLE,
                'd' => 0,
                // 'f' (focusable) and 't' (text cut off) name no ScreenTree flag.
                _ => 0,
            };
        }
        if !f[3].contains('d') {
            flags |= crate::screen::ENABLED;
        }
        elements.push(Element {
            depth: f[0].parse().unwrap_or(0),
            window: 0,
            bounds: Rect {
                left: bl,
                top: bt,
                right: br,
                bottom: bb,
            },
            text: f[5].to_string(),
            desc: f[6].to_string(),
            id: f[2].to_string(),
            class: f[1].into(),
            hint: f[7].to_string(),
            error: String::new(),
            flags,
            parent: None,
            package: "".into(),
        });
    }
    let width = if l0 > r0 { 0 } else { r0 - l0 };
    let height = if t0 > b0 { 0 } else { b0 - t0 };
    (elements, width, height)
}

/// The key's name as `key NAME` takes it: the KEYCODE_ constant's name, which
/// KeyEvent.keyCodeFromString("KEYCODE_" + name) resolves (Host.java `key`).
fn key_name(k: Key) -> &'static str {
    match k {
        Key::Enter => "ENTER",
        Key::Backspace => "DEL",
        Key::Back => "BACK",
        Key::Home => "HOME",
        Key::Lock | Key::Power => "POWER",
        Key::Tab => "TAB",
        Key::Escape => "ESCAPE",
        Key::Space => "SPACE",
        Key::Menu => "MENU",
        Key::Search => "SEARCH",
        Key::VolumeUp => "VOLUME_UP",
        Key::VolumeDown => "VOLUME_DOWN",
        Key::Camera => "CAMERA",
        Key::DpadUp => "DPAD_UP",
        Key::DpadDown => "DPAD_DOWN",
        Key::DpadLeft => "DPAD_LEFT",
        Key::DpadRight => "DPAD_RIGHT",
        Key::DpadCenter => "DPAD_CENTER",
        Key::MediaPlayPause => "MEDIA_PLAY_PAUSE",
        Key::MediaStop => "MEDIA_STOP",
        Key::MediaNext => "MEDIA_NEXT",
        Key::MediaPrevious => "MEDIA_PREVIOUS",
        Key::MediaRewind => "MEDIA_REWIND",
        Key::MediaFastForward => "MEDIA_FAST_FORWARD",
    }
}

static SHOT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl Device for ApksimDevice {
    fn platform(&self) -> &'static str {
        "apksim"
    }

    fn screen(&mut self) -> Result<ScreenTree> {
        self.read_screen()
    }

    fn screen_rect(&mut self) -> Result<Rect> {
        if self.size.0 == 0 {
            self.read_screen()?;
        }
        Ok(Rect {
            left: 0,
            top: 0,
            right: self.size.0,
            bottom: self.size.1,
        })
    }

    fn tap(&mut self, x: i32, y: i32) -> Result<()> {
        self.cmd(&format!("tap {x} {y}"))?;
        Ok(())
    }

    fn long_press(&mut self, x: i32, y: i32, ms: u64) -> Result<()> {
        // `drag` holds still before lifting and never flings (Host.java), so a press held in
        // place is a drag onto itself.
        self.cmd(&format!("drag {x} {y} {x} {y} {ms}"))?;
        Ok(())
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32), ms: u64, end: SwipeEnd) -> Result<()> {
        let cmd = match end {
            // SwipeEnd::Cancel has no counterpart: a drag is the closest that never flings.
            SwipeEnd::Fling => "swipe",
            SwipeEnd::Still | SwipeEnd::Cancel => "drag",
        };
        self.cmd(&format!(
            "{cmd} {} {} {} {} {}",
            from.0, from.1, to.0, to.1, ms
        ))?;
        Ok(())
    }

    fn press_key(&mut self, key: Key) -> Result<()> {
        self.cmd(&format!("key {}", key_name(key)))?;
        Ok(())
    }

    fn input_text(&mut self, text: &str) -> Result<()> {
        // `type` collapses whitespace (its arguments join with one space); `type64` types the
        // text as it is (Host.java).
        self.cmd(&format!(
            "type64 {}",
            crate::websocket::base64(text.as_bytes())
        ))?;
        Ok(())
    }

    fn erase_text(&mut self, chars: usize) -> Result<()> {
        // `key NAME [COUNT]` repeats the key (Host.java `key`).
        self.cmd(&format!("key DEL {chars}"))?;
        Ok(())
    }

    /// Nothing to measure: apksim has no marker of its own.
    fn mark(&mut self) -> Result<()> {
        Ok(())
    }

    /// `settle MAX_MS QUIET_MS` (Host.java `Settle`): answered once the UI has been quiet for
    /// QUIET_MS (no frame drawn), or with an error after MAX_MS. Whether the tree changed in
    /// that time is ours to tell, so it is read before and after.
    fn settle(&mut self, no_change: Duration, timeout: Duration) -> Result<Settled> {
        let before = self.read_screen()?;
        let mut timed_out = false;
        match self.cmd(&format!(
            "settle {} {}",
            timeout.as_millis(),
            no_change.as_millis()
        )) {
            Ok(_) => {}
            Err(e) if e.to_string().starts_with("not settled") => timed_out = true,
            Err(e) => return Err(e),
        };
        let after = self.read_screen()?;
        Ok(Settled {
            changed: before.fingerprint() != after.fingerprint(),
            timed_out,
        })
    }

    /// The instance is one app (started with its APK); the name is not ours to pick. A launch
    /// is `restart`: every activity is finished and rebuilt without saved state, so
    /// clearState's in-memory reset is part of it (app data has no in-channel erase).
    fn launch_app(&mut self, _app: &str, o: &LaunchOptions) -> Result<()> {
        if o.clear_keychain {
            bail!("apksim has no keychain to clear");
        }
        for (name, value) in &o.permissions {
            if name.eq_ignore_ascii_case("all") {
                bail!("apksim cannot list an app's permissions: name them one by one");
            }
            let verb = match value.to_ascii_lowercase().as_str() {
                "allow" => "grant",
                "deny" | "unset" => "revoke",
                other => bail!("permission value `{other}` is not allow, deny or unset"),
            };
            // A bare NAME is completed to android.permission.NAME (Permissions.java `grant`).
            self.cmd(&format!("permission {verb} {name}"))?;
        }
        self.cmd("restart")?;
        self.settle(Duration::from_millis(200), Duration::from_secs(5))?;
        Ok(())
    }

    /// `home`: the task goes to the back, the activity stops, the process stays
    /// (DeviceControls `hide`) — apksim has no force-stop.
    fn stop_app(&mut self, _app: &str) -> Result<()> {
        self.cmd("home")?;
        Ok(())
    }

    /// The control channel has no command that erases app data; `ctl.py erase` does it
    /// out of band, on the instance's data folder on disk.
    fn clear_state(&mut self, _app: &str) -> Result<()> {
        bail!("apksim clears app data out of band (`ctl.py erase PKG`); the control channel has no command for it")
    }

    /// `shot FILE` writes the frame's PNG next to us: the instance is local (loopback-only).
    fn screenshot(&mut self) -> Result<Vec<u8>> {
        let path = std::env::temp_dir().join(format!(
            "miniestro-apksim-{}-{}.png",
            std::process::id(),
            SHOT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        self.cmd(&format!("shot {}", path.display()))?;
        let png = std::fs::read(&path)
            .map_err(|e| anyhow!("the apksim shot is not at {}: {e}", path.display()))?;
        let _ = std::fs::remove_file(&path);
        Ok(png)
    }

    fn set_dark_mode(&mut self, on: Option<bool>) -> Result<()> {
        // `appearance dark|light|toggle` (DeviceControls `appearance`).
        self.cmd(match on {
            Some(true) => "appearance dark",
            Some(false) => "appearance light",
            None => "appearance toggle",
        })?;
        Ok(())
    }
}

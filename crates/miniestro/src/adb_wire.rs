//! The adb server's own protocol over TCP, so a request costs a socket round trip instead of
//! starting `adb` (~60 ms each on Windows). Callers fall back to `adb` when this fails.
//!
//! A request is its length (4 hex digits) and text; the server answers `OKAY`, or `FAIL` with a
//! length-prefixed reason. `host:` requests answer and close; `host:transport:<serial>` points
//! the connection at a device, after which a service such as `shell:` streams its output.

use anyhow::{anyhow, bail, Context, Result};
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

/// How long a shell read may hear nothing before the device is called wedged. Bytes arriving
/// reset it, so a command that keeps talking is never cut off.
pub const SHELL_IDLE: Duration = Duration::from_secs(60);

pub struct AdbWire {
    /// None: a server this client can't reach (a Unix socket): `adb` is started instead.
    addr: Option<SocketAddr>,
    /// How long a shell read may hear nothing (SHELL_IDLE, unless a test asks for less).
    idle: Duration,
}

impl AdbWire {
    /// The adb server this machine's `adb` uses (ADB_SERVER_SOCKET, else
    /// ANDROID_ADB_SERVER_PORT, else 5037).
    pub fn local() -> AdbWire {
        let var = |v| std::env::var(v).ok();
        AdbWire::from_env(
            var("ADB_SERVER_SOCKET").as_deref(),
            var("ANDROID_ADB_SERVER_PORT").as_deref(),
        )
    }

    /// The server `adb` finds from ADB_SERVER_SOCKET (`socket`: `tcp:<port>` or
    /// `tcp:<host>:<port>`) and ANDROID_ADB_SERVER_PORT (`port`), as adb reads them. The host
    /// is an IP address or `localhost`: one to look up is left to `adb` (no name resolver is
    /// linked into miniestro).
    pub fn from_env(socket: Option<&str>, port: Option<&str>) -> AdbWire {
        let addr = match socket {
            Some(s) => s
                .strip_prefix("tcp:")
                .and_then(|rest| match rest.rsplit_once(':') {
                    Some((host, p)) => {
                        let ip = match host.trim_start_matches('[').trim_end_matches(']') {
                            "localhost" => IpAddr::from([127, 0, 0, 1]),
                            literal => literal.parse().ok()?,
                        };
                        Some(SocketAddr::new(ip, p.parse().ok()?))
                    }
                    None => Some(SocketAddr::from((
                        [127, 0, 0, 1],
                        rest.parse::<u16>().ok()?,
                    ))),
                }),
            None => Some(SocketAddr::from((
                [127, 0, 0, 1],
                port.and_then(|p| p.parse().ok()).unwrap_or(5037),
            ))),
        };
        AdbWire {
            addr,
            idle: SHELL_IDLE,
        }
    }

    pub fn at(port: u16) -> AdbWire {
        AdbWire {
            addr: Some(SocketAddr::from(([127, 0, 0, 1], port))),
            idle: SHELL_IDLE,
        }
    }

    /// A wire that gives a silent shell `idle` before it gives up, for the tests to shorten.
    pub fn with_idle(mut self, idle: Duration) -> AdbWire {
        self.idle = idle;
        self
    }

    /// Where the server is, if this client can reach it.
    pub fn addr(&self) -> Option<SocketAddr> {
        self.addr
    }

    fn connect(&self) -> Result<TcpStream> {
        let addr = self
            .addr
            .ok_or_else(|| anyhow!("ADB_SERVER_SOCKET names no TCP address"))?;
        let s = TcpStream::connect_timeout(&addr, Duration::from_millis(500))
            .with_context(|| format!("no adb server at {addr}"))?;
        s.set_nodelay(true)?;
        s.set_read_timeout(Some(Duration::from_secs(10)))?;
        Ok(s)
    }

    /// Serials of the devices in `device` state.
    pub fn devices(&self) -> Result<Vec<String>> {
        let mut s = self.connect()?;
        request(&mut s, "host:devices")?;
        let text = read_counted(&mut s)?;
        Ok(text
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter(|(_, state)| state.trim() == "device")
            .map(|(serial, _)| serial.to_string())
            .collect())
    }

    /// Forwards local TCP `local` to the device's `remote` (rebinding a forward already there).
    pub fn forward(&self, serial: &str, local: u16, remote: u16) -> Result<()> {
        let mut s = self.connect()?;
        request(
            &mut s,
            &format!("host-serial:{serial}:forward:tcp:{local};tcp:{remote}"),
        )?;
        // A forward answers a second time once the listener is bound.
        status(&mut s)
    }

    /// Runs `cmd` in the device's shell; its output, until the command ends.
    pub fn shell(&self, serial: &str, cmd: &str) -> Result<TcpStream> {
        let mut s = self.connect()?;
        request(&mut s, &format!("host:transport:{serial}"))?;
        request(&mut s, &format!("shell:{cmd}"))?;
        // A wedged device says nothing for as long as it is asked to: give up at the deadline.
        s.set_read_timeout(Some(self.idle))?;
        Ok(s)
    }
}

/// What an `adb` command gave: whether it exited 0, and its output.
#[derive(Debug, Default)]
pub struct AdbOutput {
    pub success: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl AdbWire {
    /// `adb -s <serial> <args>` through the server, for the commands this speaks: a shell with
    /// its command, forward and reverse, and their removals;
    /// what adb would have printed. None for any other command. An error is the server's
    /// refusal or a broken connection: the caller runs `adb` then, for its own result.
    pub fn adb(&self, serial: &str, args: &[&str]) -> Option<Result<AdbOutput>> {
        match args {
            ["shell", cmd] => Some(self.shell_v2(serial, cmd)),
            ["forward", "--remove", local] => {
                Some(self.host_forward(serial, &format!("killforward:{local}")))
            }
            ["reverse", "--remove", remote] => {
                Some(self.reverse(serial, &format!("killforward:{remote}")))
            }
            ["forward", local, remote] if !local.starts_with('-') => {
                Some(self.host_forward(serial, &format!("forward:{local};{remote}")))
            }
            ["reverse", remote, local] if !remote.starts_with('-') => {
                Some(self.reverse(serial, &format!("forward:{remote};{local}")))
            }
            _ => None,
        }
    }

    /// A `reverse:` request on the device's transport, answered as `adb reverse` answers it:
    /// the service's OKAY, the device's status, and the port it bound, if it picked one.
    fn reverse(&self, serial: &str, service: &str) -> Result<AdbOutput> {
        let mut s = self.connect()?;
        request(&mut s, &format!("host:transport:{serial}"))?;
        request(&mut s, &format!("reverse:{service}"))?;
        status(&mut s)?;
        bound_port(&mut s)
    }

    /// A `host-serial:` forward request, answered as `adb forward` answers it: two OKAYs (the
    /// connect, then the listener's status) and the port it bound, if it picked one.
    fn host_forward(&self, serial: &str, service: &str) -> Result<AdbOutput> {
        let mut s = self.connect()?;
        request(&mut s, &format!("host-serial:{serial}:{service}"))?;
        status(&mut s)?;
        bound_port(&mut s)
    }
}

/// The shell service `adb shell <cmd>` asks for when it has no terminal: the shell protocol
/// (output and exit status in packets), no pty, and adb's TERM (`term`) passed on.
pub fn shell_service(term: Option<&str>, cmd: &str) -> String {
    match term {
        Some(t) => format!("shell,v2,TERM={t},raw:{cmd}"),
        None => format!("shell,v2,raw:{cmd}"),
    }
}

impl AdbWire {
    /// `adb shell <cmd>`: its output and whether it exited 0, through the shell protocol. Its
    /// stdin is closed at once, as adb's is when it runs with none.
    fn shell_v2(&self, serial: &str, cmd: &str) -> Result<AdbOutput> {
        let mut s = self.connect()?;
        request(&mut s, &format!("host:transport:{serial}"))?;
        request(
            &mut s,
            &shell_service(std::env::var("TERM").ok().as_deref(), cmd),
        )?;
        // As long as the command takes, as for adb, but not as long as a silent device holds:
        // the deadline is of silence, and a command that keeps talking is not cut off.
        s.set_read_timeout(Some(self.idle))?;
        s.write_all(&[SHELL_CLOSE_STDIN, 0, 0, 0, 0])?;
        let mut out = AdbOutput::default();
        loop {
            let mut head = [0u8; 5];
            read_shell(&mut s, &mut head, cmd)
                .context("the shell ended without its exit status")?;
            let mut body = vec![0u8; shell_len(head, cmd)?];
            read_shell(&mut s, &mut body, cmd)?;
            match head[0] {
                SHELL_STDOUT => out.stdout.extend(body),
                SHELL_STDERR => out.stderr.extend(body),
                SHELL_EXIT => {
                    out.success = body.first() == Some(&0);
                    return Ok(out);
                }
                _ => {}
            }
        }
    }
}

/// The shell protocol's packet ids (adb's ShellProtocol).
const SHELL_STDOUT: u8 = 1;
const SHELL_STDERR: u8 = 2;
const SHELL_EXIT: u8 = 3;
const SHELL_CLOSE_STDIN: u8 = 4;

/// The port a forward or reverse bound, printed as adb prints it (with a newline), or nothing.
fn bound_port(s: &mut TcpStream) -> Result<AdbOutput> {
    let port = match read_counted(s) {
        Ok(p) => p,
        Err(e)
            if e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::UnexpectedEof) =>
        {
            String::new()
        }
        Err(e) => return Err(e),
    };
    let stdout = if port.is_empty() {
        Vec::new()
    } else {
        format!("{port}\n").into_bytes()
    };
    Ok(AdbOutput {
        success: true,
        stdout,
        stderr: Vec::new(),
    })
}

impl AdbWire {
    /// Writes `bytes` to the device's `path` with `mode`, through the sync service: `SEND`,
    /// `DATA` packets of at most 64 KiB, `DONE`; each id followed by a little-endian u32. The
    /// file's modification time there is now.
    pub fn push(&self, serial: &str, bytes: &[u8], path: &str, mode: u32) -> Result<()> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as u32)
            .unwrap_or(0);
        self.push_at(serial, bytes, path, mode, now)
    }

    /// `push`, the file's modification time on the device being `mtime` (seconds since 1970):
    /// `adb push` gives it the local file's.
    pub fn push_at(
        &self,
        serial: &str,
        bytes: &[u8],
        path: &str,
        mode: u32,
        mtime: u32,
    ) -> Result<()> {
        let mut s = self.connect()?;
        request(&mut s, &format!("host:transport:{serial}"))?;
        request(&mut s, "sync:")?;
        // As adb sends it: a regular file's st_mode.
        let target = format!("{path},{}", 0o100000 | mode);
        let mut out = Vec::with_capacity(bytes.len() + target.len() + 64);
        let mut packet = |id: &[u8], n: u32, body: &[u8]| {
            out.extend_from_slice(id);
            out.extend_from_slice(&n.to_le_bytes());
            out.extend_from_slice(body);
        };
        packet(b"SEND", target.len() as u32, target.as_bytes());
        for chunk in bytes.chunks(64 * 1024) {
            packet(b"DATA", chunk.len() as u32, chunk);
        }
        packet(b"DONE", mtime, &[]);
        s.write_all(&out)?;
        let mut head = [0u8; 8];
        s.read_exact(&mut head)
            .context("the adb server closed the connection")?;
        let n = u32::from_le_bytes(head[4..].try_into().unwrap()) as usize;
        match &head[..4] {
            b"OKAY" => {
                let _ = s.write_all(b"QUIT\0\0\0\0");
                Ok(())
            }
            b"FAIL" => {
                let mut why = vec![0u8; n.min(4096)];
                s.read_exact(&mut why)?;
                bail!("adb push: {}", String::from_utf8_lossy(&why))
            }
            other => bail!("adb sync answered '{}'", String::from_utf8_lossy(other)),
        }
    }
}

fn request(s: &mut TcpStream, text: &str) -> Result<()> {
    if text.len() > 0xffff {
        bail!("adb request too long");
    }
    s.write_all(format!("{:04x}{text}", text.len()).as_bytes())?;
    status(s)
}

fn status(s: &mut TcpStream) -> Result<()> {
    let mut st = [0u8; 4];
    s.read_exact(&mut st)
        .context("the adb server closed the connection")?;
    match &st {
        b"OKAY" => Ok(()),
        b"FAIL" => Err(anyhow!("adb: {}", read_counted(s).unwrap_or_default())),
        other => bail!("adb server answered '{}'", String::from_utf8_lossy(other)),
    }
}

fn read_counted(s: &mut TcpStream) -> Result<String> {
    let mut len = [0u8; 4];
    s.read_exact(&mut len)?;
    let n = usize::from_str_radix(std::str::from_utf8(&len)?, 16)?;
    let mut body = vec![0u8; n];
    s.read_exact(&mut body)?;
    Ok(String::from_utf8_lossy(&body).to_string())
}

/// The error a shell that hears nothing is dropped with: the command, and how long it waited.
pub fn silence_error(cmd: &str, waited: Duration) -> anyhow::Error {
    anyhow!(
        "`{cmd}` said nothing for {:.1}s, so its shell was dropped",
        waited.as_secs_f32()
    )
}

/// `read_exact`, except that a read meeting no byte for the wire's idle deadline is the silence
/// error rather than the socket's own.
/// A packet's declared body length. It arrives from the device, so it is refused before it sizes
/// an allocation: a corrupt or hostile stream could otherwise ask for 4 GiB.
fn shell_len(head: [u8; 5], cmd: &str) -> Result<usize> {
    let len = u32::from_le_bytes(head[1..].try_into().unwrap()) as usize;
    if len > crate::agent::MAX_FRAME {
        bail!(
            "the shell packet for `{cmd}` declares {len} bytes: the most is {}",
            crate::agent::MAX_FRAME
        );
    }
    Ok(len)
}

fn read_shell(s: &mut TcpStream, buf: &mut [u8], cmd: &str) -> Result<()> {
    let started = std::time::Instant::now();
    match s.read_exact(buf) {
        Ok(()) => Ok(()),
        Err(e) if timed_out(&e) => Err(silence_error(cmd, started.elapsed())),
        Err(e) => Err(e.into()),
    }
}

/// Whether an io error is a read that timed out: `WouldBlock` on Unix, `TimedOut` on Windows.
pub fn timed_out(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(declared: u32) -> [u8; 5] {
        let mut head = [0u8; 5];
        head[0] = SHELL_STDOUT;
        head[1..].copy_from_slice(&declared.to_le_bytes());
        head
    }

    #[test]
    fn a_shell_packet_past_a_frame_is_refused_before_it_sizes_an_allocation() {
        for declared in [crate::agent::MAX_FRAME as u32 + 1, u32::MAX] {
            let e = shell_len(head(declared), "printf hi")
                .unwrap_err()
                .to_string();
            assert!(e.contains(&crate::agent::MAX_FRAME.to_string()), "{e}");
            assert!(e.contains("printf hi"), "{e}");
        }
    }

    #[test]
    fn a_shell_packet_within_a_frame_has_the_length_it_declares() {
        assert_eq!(shell_len(head(0), "printf hi").unwrap(), 0);
        assert_eq!(shell_len(head(64), "printf hi").unwrap(), 64);
    }
}

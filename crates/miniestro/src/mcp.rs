//! `miniestro mcp`: a Model Context Protocol server over stdio, so an AI agent can look at the
//! device's screen and drive the app with flow commands, one call at a time. The device stays
//! connected between calls; it is connected on the first call that needs it.
//!
//! Tools: `look` (what is on screen, a line per element), `run` (flow commands as YAML, then
//! each step's result and the screen after), `save` (the commands that ran, as a flow file),
//! `screenshot` (a PNG).

use crate::device::Device;
use crate::flow::{check_app_id, parse_flow};
use crate::runner::{RunOptions, Runner, StepStatus};
use crate::screen::ScreenTree;
use anyhow::Result;
use serde_json::Value;
use std::time::Duration;

pub type DeviceFactory = Box<dyn FnMut() -> Result<Box<dyn Device>>>;

pub struct McpServer {
    connect: DeviceFactory,
    device: Option<Box<dyn Device>>,
    app_id: Option<String>,
    /// The commands of each `run` that passed, in order: what `save` writes.
    sent: Vec<String>,
}

const PROTOCOL_VERSION: &str = "2025-06-18";

impl McpServer {
    pub fn new(connect: DeviceFactory) -> Self {
        McpServer {
            connect,
            device: None,
            app_id: None,
            sent: Vec::new(),
        }
    }

    /// The reply to one JSON-RPC message; notifications get none.
    pub fn handle(&mut self, msg: &Value) -> Option<Value> {
        let id = msg.get("id")?.clone();
        let method = msg["method"].as_str().unwrap_or("");
        let result = match method {
            "initialize" => {
                let version = msg["params"]["protocolVersion"]
                    .as_str()
                    .unwrap_or(PROTOCOL_VERSION);
                Ok(object([
                    ("capabilities", fixed(r#"{"tools": {}}"#)),
                    ("instructions", INSTRUCTIONS.into()),
                    ("protocolVersion", version.into()),
                    (
                        "serverInfo",
                        object([
                            ("name", "miniestro".into()),
                            ("version", env!("CARGO_PKG_VERSION").into()),
                        ]),
                    ),
                ]))
            }
            "ping" => Ok(fixed("{}")),
            "tools/list" => Ok(fixed(TOOLS)),
            "tools/call" => Ok(self.call_tool(&msg["params"])),
            _ => Err((-32601, format!("method {method} is not supported"))),
        };
        Some(match result {
            Ok(r) => object([("jsonrpc", "2.0".into()), ("id", id), ("result", r)]),
            Err((code, message)) => object([
                ("jsonrpc", "2.0".into()),
                ("id", id),
                (
                    "error",
                    object([("code", code.into()), ("message", message.into())]),
                ),
            ]),
        })
    }

    fn device(&mut self) -> Result<&mut Box<dyn Device>> {
        if self.device.is_none() {
            self.device = Some((self.connect)()?);
        }
        Ok(self.device.as_mut().unwrap())
    }

    fn call_tool(&mut self, params: &Value) -> Value {
        let args = &params["arguments"];
        let outcome = match params["name"].as_str().unwrap_or("") {
            "look" => self
                .device()
                .and_then(|d| d.screen())
                .map(|s| (describe_screen(&s), false)),
            "run" => self.run(args),
            "save" => self.save(args),
            "screenshot" => {
                return match self.device().and_then(|d| d.screenshot()) {
                    Ok(png) => {
                        let image = object([
                            ("type", "image".into()),
                            ("mimeType", "image/png".into()),
                            ("data", base64(&png).into()),
                        ]);
                        object([
                            ("content", Value::Array(vec![image])),
                            ("isError", false.into()),
                        ])
                    }
                    Err(e) => text_result(&format!("{e:#}"), true),
                }
            }
            other => Ok((format!("no tool named {other}"), true)),
        };
        match outcome {
            Ok((text, is_error)) => text_result(&text, is_error),
            Err(e) => text_result(&format!("{e:#}"), true),
        }
    }

    fn run(&mut self, args: &Value) -> Result<(String, bool)> {
        if let Some(app) = args["appId"].as_str() {
            self.app_id = Some(app.to_string());
        }
        let commands = args["commands"].as_str().unwrap_or("");
        let app = self.app_id.clone().unwrap_or_else(|| "unknown.app".into());
        let flow = match check_app_id(&app).and_then(|()| {
            parse_flow(&format!("appId: {app}\n---\n{commands}\n"), None).map_err(|e| e.msg)
        }) {
            Ok(f) => f,
            Err(e) => return Ok((e, true)),
        };
        let timeout = Duration::from_millis(args["timeoutMs"].as_u64().unwrap_or(10_000));
        let opts = RunOptions {
            lookup_timeout: timeout,
            optional_lookup_timeout: timeout,
            condition_timeout: timeout.min(Duration::from_secs(7)),
            ..Default::default()
        };
        let dev = self.device()?;
        let result = Runner::new(dev.as_mut(), opts).run_flow(&flow);
        let mut text = String::new();
        for s in &result.steps {
            let word = match s.status {
                StepStatus::Passed => "passed",
                StepStatus::Failed => "FAILED",
                StepStatus::Warned => "warned",
                StepStatus::Skipped => "skipped",
            };
            text.push_str(&format!(
                "{:indent$}{word} {} ({} ms){}\n",
                "",
                s.name,
                s.duration.as_millis(),
                s.error
                    .as_ref()
                    .map(|e| format!(": {e}"))
                    .unwrap_or_default(),
                indent = 2 * s.depth.saturating_sub(1)
            ));
        }
        let failed = result.error.is_some();
        if let Some(e) = &result.error {
            text.push_str(&format!("error: {e}\n"));
        }
        text.push_str("\nScreen now:\n");
        text.push_str(&describe_screen(&dev.screen()?));
        if !failed && !commands.trim().is_empty() {
            self.sent.push(commands.trim().to_string());
        }
        Ok((text, failed))
    }

    /// Writes the commands that ran (or `commands`, given) as a flow file: the session an agent
    /// drove becomes the test that runs it again.
    fn save(&mut self, args: &Value) -> Result<(String, bool)> {
        let Some(path) = args["path"].as_str().filter(|p| !p.is_empty()) else {
            return Ok(("save needs a path for the flow file".into(), true));
        };
        if let Some(app) = args["appId"].as_str() {
            self.app_id = Some(app.to_string());
        }
        let app = self.app_id.clone().unwrap_or_else(|| "unknown.app".into());
        if let Err(e) = check_app_id(&app) {
            return Ok((e, true));
        }
        let body = match args["commands"].as_str() {
            Some(c) => c.trim().to_string(),
            None => self.sent.join("\n"),
        };
        if body.is_empty() {
            return Ok(("nothing ran to save yet".into(), true));
        }
        let yaml = format!("appId: {app}\n---\n{body}\n");
        // Written only when it parses: a flow file that fails to parse is worse than none.
        if let Err(e) = parse_flow(&yaml, Some(std::path::Path::new(path))) {
            return Ok((e.msg, true));
        }
        let file = std::path::Path::new(path);
        if let Some(dir) = file.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(file, &yaml)?;
        Ok((format!("saved {path}\n{yaml}"), false))
    }
}

fn text_result(text: &str, is_error: bool) -> Value {
    let content = object([("type", "text".into()), ("text", text.into())]);
    object([
        ("content", Value::Array(vec![content])),
        ("isError", is_error.into()),
    ])
}

// The fixed replies are JSON text, parsed when sent, and the rest is put together by `object`:
// a json! literal expands into its own run of map inserts in the binary. (Keys print in sorted
// order either way.)

fn fixed(json: &str) -> Value {
    serde_json::from_str(json).expect("a fixed reply is JSON")
}

/// An object of these fields.
pub fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in fields {
        m.insert(k.to_string(), v);
    }
    Value::Object(m)
}

const INSTRUCTIONS: &str = "Drive an app (Android, iOS) or a web page: `look` to see the screen, `run` to execute Maestro flow commands (tapOn, inputText, assertVisible, swipe...), `save` to write the commands that ran as a flow file, `screenshot` for a picture.";

const TOOLS: &str = r#"{"tools": [
    {
        "name": "look",
        "description": "List what is on the device's screen: one line per element with its text, id, position and whether it is clickable.",
        "inputSchema": {"type": "object", "properties": {}}
    },
    {
        "name": "run",
        "description": "Run Maestro flow commands (YAML list) on the device, e.g. \"- tapOn: Sign in\\n- inputText: hello\". Returns each step's result and the screen afterwards.",
        "inputSchema": {"type": "object", "properties": {
            "commands": {"type": "string", "description": "A YAML list of Maestro commands"},
            "appId": {"type": "string", "description": "The app for launchApp / stopApp (on the web, the page's URL); remembered for later calls"},
            "timeoutMs": {"type": "integer", "description": "How long a command waits for its element (default 10000)"}
        }, "required": ["commands"]}
    },
    {
        "name": "save",
        "description": "Write a flow file (appId and the commands that ran) so the session can be run again as a test. Every `run` that passed is kept, in order; pass `commands` to save just those.",
        "inputSchema": {"type": "object", "properties": {
            "path": {"type": "string", "description": "Where the flow file goes, e.g. flows/checkout.yaml"},
            "appId": {"type": "string", "description": "The app for the flow's header (default: the one this session ran)"},
            "commands": {"type": "string", "description": "A YAML list to save instead of what ran"}
        }, "required": ["path"]}
    },
    {
        "name": "screenshot",
        "description": "A PNG screenshot of the device's screen.",
        "inputSchema": {"type": "object", "properties": {}}
    }
]}"#;

/// One line per element a selector could match that has a label or an id.
pub fn describe_screen(s: &ScreenTree) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for (i, e) in s.elements.iter().enumerate() {
        let label = e.label();
        if !s.matchable(i) || (label.is_empty() && e.id.is_empty()) {
            continue;
        }
        // Written straight into the description: no string made for each part of a line.
        let b = e.bounds;
        if !label.is_empty() {
            let _ = write!(out, "\"{label}\" ");
        }
        if !e.id.is_empty() {
            let _ = write!(out, "#{} ", e.id.rsplit('/').next().unwrap_or(&e.id));
        }
        let _ = write!(out, "[{},{} {}x{}]", b.left, b.top, b.width(), b.height());
        if e.clickable() {
            out.push_str(" clickable");
        }
        out.push('\n');
    }
    out
}

/// Standard, padded base64 (RFC 4648), for the screenshot an MCP image carries.
pub fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    // Into bytes sized once, four per three in ('=' where the last group runs short), then
    // one String of them (all ASCII): not a char at a time.
    let mut out = vec![b'='; bytes.len().div_ceil(3) * 4];
    for (o, c) in out.as_chunks_mut::<4>().0.iter_mut().zip(bytes.chunks(3)) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for (i, d) in o.iter_mut().take(c.len() + 1).enumerate() {
            *d = ABC[(n >> (18 - 6 * i) & 63) as usize];
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_app_id_that_would_break_the_flow_header_is_an_error() {
        let mut s = McpServer::new(Box::new(|| Err(anyhow::anyhow!("no device in this test"))));
        let r = s.call_tool(&object([
            ("name", "run".into()),
            (
                "arguments",
                json!({
                    "appId": "com.app\n---\n- launchApp:",
                    "commands": "- assertVisible: Sign in"
                }),
            ),
        ]));
        let text = r["content"][0]["text"].as_str().unwrap_or_default();
        assert_eq!(r["isError"], true, "{r}");
        assert!(
            text.contains("appId") && text.contains("---"),
            "the appId is named in the error: {text}"
        );
    }
}

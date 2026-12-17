//! `miniestro mcp`: the Model Context Protocol server, against a fake device.

use miniestro::mcp::McpServer;
use miniestro::testing::{node, FakeDevice, FakeScreen};
use serde_json::{json, Value};

fn server() -> McpServer {
    McpServer::new(Box::new(|| {
        let mut d = FakeDevice::new();
        d.add_screen(
            "home",
            FakeScreen::new(vec![node("Sign in", [100, 100, 300, 160])
                .goes_to("welcome")
                .id("com.app:id/login")]),
        );
        d.add_screen(
            "welcome",
            FakeScreen::new(vec![node("Welcome", [100, 100, 300, 160])]),
        );
        d.show("home");
        Ok(Box::new(d))
    }))
}

fn call(s: &mut McpServer, id: i64, method: &str, params: Value) -> Value {
    s.handle(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .expect("a reply")
}

fn tool_text(reply: &Value) -> String {
    reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn initialize_names_the_server_and_offers_tools() {
    let mut s = server();
    let r = call(
        &mut s,
        1,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}),
    );
    assert_eq!(r["id"], 1);
    assert_eq!(r["result"]["serverInfo"]["name"], "miniestro");
    assert!(r["result"]["capabilities"]["tools"].is_object());
}

#[test]
fn notifications_get_no_reply() {
    let mut s = server();
    assert!(s
        .handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
        .is_none());
}

#[test]
fn tools_list_describes_look_run_and_screenshot() {
    let mut s = server();
    let r = call(&mut s, 2, "tools/list", json!({}));
    let names: Vec<&str> = r["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["look", "run", "save", "screenshot"]);
    for t in r["result"]["tools"].as_array().unwrap() {
        assert_eq!(t["inputSchema"]["type"], "object");
    }
}

#[test]
fn look_lists_what_is_on_screen_compactly() {
    let mut s = server();
    let text = tool_text(&call(
        &mut s,
        3,
        "tools/call",
        json!({"name": "look", "arguments": {}}),
    ));
    assert!(text.contains("\"Sign in\""), "{text}");
    assert!(text.contains("#login"), "{text}");
}

#[test]
fn run_executes_flow_commands_and_reports_each_step_and_the_new_screen() {
    let mut s = server();
    let r = call(
        &mut s,
        4,
        "tools/call",
        json!({"name": "run", "arguments": {"commands": "- tapOn: Sign in\n- assertVisible: Welcome"}}),
    );
    assert_eq!(r["result"]["isError"], false);
    let text = tool_text(&r);
    assert!(
        text.contains("passed") && text.contains("Tap on \"Sign in\""),
        "{text}"
    );
    assert!(
        text.contains("\"Welcome\""),
        "the screen after the commands: {text}"
    );
}

#[test]
fn save_writes_the_commands_the_session_ran_as_a_flow() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("flows/checkout.yaml");
    let mut s = server();
    let r = call(
        &mut s,
        10,
        "tools/call",
        json!({"name": "run", "arguments": {"appId": "com.app", "commands": "- tapOn: Sign in\n- assertVisible: Welcome"}}),
    );
    assert_eq!(r["result"]["isError"], false, "{}", tool_text(&r));
    let r = call(
        &mut s,
        11,
        "tools/call",
        json!({"name": "save", "arguments": {"path": path.to_str().unwrap()}}),
    );
    assert_eq!(r["result"]["isError"], false, "{}", tool_text(&r));
    let written = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        written,
        "appId: com.app\n---\n- tapOn: Sign in\n- assertVisible: Welcome\n"
    );
    assert!(
        miniestro::flow::parse_flow(&written, Some(&path)).is_ok(),
        "what is saved is a flow: {written}"
    );
}

#[test]
fn save_leaves_out_the_commands_of_a_failed_run() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f.yaml");
    let mut s = server();
    call(
        &mut s,
        12,
        "tools/call",
        json!({"name": "run", "arguments": {"commands": "- tapOn: Nowhere", "timeoutMs": 100}}),
    );
    call(
        &mut s,
        13,
        "tools/call",
        json!({"name": "run", "arguments": {"commands": "- assertVisible: Sign in"}}),
    );
    call(
        &mut s,
        14,
        "tools/call",
        json!({"name": "save", "arguments": {"path": path.to_str().unwrap()}}),
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "appId: unknown.app\n---\n- assertVisible: Sign in\n"
    );
}

#[test]
fn save_takes_commands_of_its_own_and_writes_no_flow_it_cannot_parse() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f.yaml");
    let mut s = server();
    let r = call(
        &mut s,
        15,
        "tools/call",
        json!({"name": "save", "arguments": {"path": path.to_str().unwrap(), "appId": "com.app", "commands": "- tapOn: {bad"}}),
    );
    assert_eq!(r["result"]["isError"], true, "{}", tool_text(&r));
    assert!(!path.exists(), "nothing written");
    let r = call(
        &mut s,
        16,
        "tools/call",
        json!({"name": "save", "arguments": {}}),
    );
    assert_eq!(r["result"]["isError"], true);
    assert!(tool_text(&r).contains("path"), "{}", tool_text(&r));
}

#[test]
fn the_device_stays_connected_between_calls() {
    let mut s = server();
    call(
        &mut s,
        5,
        "tools/call",
        json!({"name": "run", "arguments": {"commands": "- tapOn: Sign in"}}),
    );
    let text = tool_text(&call(
        &mut s,
        6,
        "tools/call",
        json!({"name": "look", "arguments": {}}),
    ));
    assert!(text.contains("Welcome"), "{text}");
}

#[test]
fn a_failing_command_is_a_tool_error_with_its_message() {
    let mut s = server();
    let r = call(
        &mut s,
        7,
        "tools/call",
        json!({"name": "run", "arguments": {"commands": "- tapOn: Nowhere", "timeoutMs": 100}}),
    );
    assert_eq!(r["result"]["isError"], true);
    assert!(tool_text(&r).contains("Nowhere"));
}

#[test]
fn invalid_yaml_is_a_tool_error_not_a_crash() {
    let mut s = server();
    let r = call(
        &mut s,
        8,
        "tools/call",
        json!({"name": "run", "arguments": {"commands": "- flyTo: moon"}}),
    );
    assert_eq!(r["result"]["isError"], true);
    assert!(tool_text(&r).contains("flyTo"));
}

#[test]
fn screenshot_returns_a_png_image() {
    let mut s = server();
    let r = call(
        &mut s,
        9,
        "tools/call",
        json!({"name": "screenshot", "arguments": {}}),
    );
    assert_eq!(r["result"]["content"][0]["type"], "image");
    assert_eq!(r["result"]["content"][0]["mimeType"], "image/png");
}

#[test]
fn an_unknown_method_is_a_json_rpc_error() {
    let mut s = server();
    let r = call(&mut s, 10, "prompts/get", json!({}));
    assert_eq!(r["error"]["code"], -32601);
}

#[test]
fn images_are_sent_as_standard_padded_base64() {
    use miniestro::mcp::base64;
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"fo"), "Zm8=");
    assert_eq!(base64(b"foo"), "Zm9v");
    assert_eq!(base64(b"foob"), "Zm9vYg==");
    assert_eq!(base64(&[0xfb, 0xff, 0xbf]), "+/+/");
    assert_eq!(base64(b"\x89PNG\r\n\x1a\n"), "iVBORw0KGgo=");
}

#[test]
fn the_fixed_replies_stay_the_same() {
    // Clients parse them, but the bytes are pinned all the same: the same keys, values and order.
    let mut s = server();
    assert_eq!(
        call(
            &mut s,
            1,
            "initialize",
            json!({"protocolVersion": "2024-11-05"})
        )
        .to_string(),
        concat!(
            r#"{"id":1,"jsonrpc":"2.0","result":{"capabilities":{"tools":{}},"instructions":"Drive an app (Android, iOS) or a web page: `look` to see the screen, `run` to execute Maestro flow commands (tapOn, inputText, assertVisible, swipe...), `save` to write the commands that ran as a flow file, `screenshot` for a picture.","protocolVersion":"2024-11-05","serverInfo":{"name":"miniestro","version":""#,
            env!("CARGO_PKG_VERSION"),
            r#""}}}"#
        )
    );
    assert_eq!(
        call(&mut s, 2, "initialize", json!({})).to_string(),
        concat!(
            r#"{"id":2,"jsonrpc":"2.0","result":{"capabilities":{"tools":{}},"instructions":"Drive an app (Android, iOS) or a web page: `look` to see the screen, `run` to execute Maestro flow commands (tapOn, inputText, assertVisible, swipe...), `save` to write the commands that ran as a flow file, `screenshot` for a picture.","protocolVersion":"2025-06-18","serverInfo":{"name":"miniestro","version":""#,
            env!("CARGO_PKG_VERSION"),
            r#""}}}"#
        )
    );
    assert_eq!(
        call(&mut s, 1, "ping", json!({})).to_string(),
        r#"{"id":1,"jsonrpc":"2.0","result":{}}"#
    );
    assert_eq!(
        call(&mut s, 3, "tools/list", json!({})).to_string(),
        r#"{"id":3,"jsonrpc":"2.0","result":{"tools":[{"description":"List what is on the device's screen: one line per element with its text, id, position and whether it is clickable.","inputSchema":{"properties":{},"type":"object"},"name":"look"},{"description":"Run Maestro flow commands (YAML list) on the device, e.g. \"- tapOn: Sign in\\n- inputText: hello\". Returns each step's result and the screen afterwards.","inputSchema":{"properties":{"appId":{"description":"The app for launchApp / stopApp (on the web, the page's URL); remembered for later calls","type":"string"},"commands":{"description":"A YAML list of Maestro commands","type":"string"},"timeoutMs":{"description":"How long a command waits for its element (default 10000)","type":"integer"}},"required":["commands"],"type":"object"},"name":"run"},{"description":"Write a flow file (appId and the commands that ran) so the session can be run again as a test. Every `run` that passed is kept, in order; pass `commands` to save just those.","inputSchema":{"properties":{"appId":{"description":"The app for the flow's header (default: the one this session ran)","type":"string"},"commands":{"description":"A YAML list to save instead of what ran","type":"string"},"path":{"description":"Where the flow file goes, e.g. flows/checkout.yaml","type":"string"}},"required":["path"],"type":"object"},"name":"save"},{"description":"A PNG screenshot of the device's screen.","inputSchema":{"properties":{},"type":"object"},"name":"screenshot"}]}}"#
    );
    assert_eq!(
        call(&mut s, 4, "prompts/get", json!({})).to_string(),
        r#"{"error":{"code":-32601,"message":"method prompts/get is not supported"},"id":4,"jsonrpc":"2.0"}"#
    );
    assert_eq!(
        call(&mut s, 5, "tools/call", json!({"name": "nope"})).to_string(),
        r#"{"id":5,"jsonrpc":"2.0","result":{"content":[{"text":"no tool named nope","type":"text"}],"isError":true}}"#
    );
}

#[test]
fn a_screen_is_described_a_line_an_element_with_its_label_id_place_and_clickability() {
    use miniestro::testing::node;
    let mut sign = node("Sign in", [10, 20, 110, 70]).el;
    sign.id = "com.app:id/login".into();
    sign.flags |= miniestro::screen::CLICKABLE;
    let mut only_id = node("", [0, 100, 50, 150]).el;
    only_id.id = "spacer".into();
    let label = node("Welcome", [0, 0, 300, 20]).el;
    let empty = node("", [0, 0, 1, 1]).el;
    let tree = miniestro::screen::ScreenTree::new(vec![label, sign, only_id, empty], 1080, 2400);
    assert_eq!(miniestro::mcp::describe_screen(&tree), "\"Welcome\" [0,0 300x20]\n\"Sign in\" #login [10,20 100x50] clickable\n#spacer [0,100 50x50]\n");
}

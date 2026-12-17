//! Suite reports: JUnit (Maestro's shape), JSON and HTML.

use miniestro::report::{
    allure, escape, html, json, junit, load_failed, save_failed, summary, FlowReport, SuiteReport,
};
use miniestro::runner::{FlowStatus, StepResult, StepStatus};
use std::collections::BTreeMap;
use std::time::Duration;

fn suite() -> SuiteReport {
    let step = |name: &str, status, error: Option<&str>| StepResult {
        name: name.into(),
        depth: 1,
        status,
        duration: Duration::from_millis(120),
        error: error.map(String::from),
    };
    let mut props = BTreeMap::new();
    props.insert("junitId".to_string(), "T-7".to_string());
    SuiteReport {
        name: "Test Suite".into(),
        device: "emulator-5554".into(),
        wall: Duration::from_millis(4200),
        flows: vec![
            FlowReport {
                name: "login".into(),
                file: "flows/login.yaml".into(),
                status: FlowStatus::Passed,
                duration: Duration::from_millis(2500),
                error: None,
                steps: vec![step("Tap on \"Sign in\"", StepStatus::Passed, None)],
                tags: vec!["smoke".into()],
                attempts: 1,
                artifacts: vec![],
                properties: props,
            },
            FlowReport {
                name: "checkout <cart>".into(),
                file: "flows/checkout.yaml".into(),
                status: FlowStatus::Failed,
                duration: Duration::from_millis(1250),
                error: Some("Element not found: \"Pay & go\"".into()),
                steps: vec![step(
                    "Tap on \"Pay & go\"",
                    StepStatus::Failed,
                    Some("Element not found: \"Pay & go\""),
                )],
                tags: vec![],
                attempts: 1,
                artifacts: vec![],
                properties: BTreeMap::new(),
            },
        ],
    }
}

#[test]
fn junit_has_one_testcase_per_flow_and_escapes_text() {
    let x = junit(&suite());
    assert!(x.starts_with("<?xml"));
    assert!(
        x.contains(r#"<testsuite name="Test Suite" device="emulator-5554" tests="2" failures="1""#),
        "{x}"
    );
    assert!(
        x.contains(
            r#"<testcase id="T-7" name="login" classname="login" time="2.500" status="SUCCESS">"#
        ),
        "{x}"
    );
    assert!(x.contains(r#"name="checkout &lt;cart&gt;""#), "{x}");
    assert!(
        x.contains(r#"<failure message="Element not found: &quot;Pay &amp; go&quot;""#),
        "{x}"
    );
    assert!(
        x.contains(r#"<property name="tags" value="smoke"/>"#),
        "{x}"
    );
}

#[test]
fn json_lists_flows_with_steps_and_totals() {
    let v: serde_json::Value = serde_json::from_str(&json(&suite())).unwrap();
    assert_eq!(v["passed"], 1);
    assert_eq!(v["failed"], 1);
    assert_eq!(v["flows"][1]["status"], "failed");
    assert_eq!(v["flows"][0]["steps"][0]["duration_ms"], 120);
    assert_eq!(v["duration_ms"], 3750, "the flows' own time");
    assert_eq!(v["wall_ms"], 4200, "the run's time");
    assert_eq!(v["flows"][1]["error"], "Element not found: \"Pay & go\"");
}

#[test]
fn html_is_a_self_contained_page_with_every_flow() {
    let h = html(&suite());
    assert!(h.starts_with("<!doctype html>"));
    assert!(h.contains("checkout &lt;cart&gt;"), "escaped: {h}");
    assert!(h.contains("login") && h.contains("flows/login.yaml"), "{h}");
    assert!(
        h.contains("4.2 min") || h.contains("4.2 s"),
        "the run's time: {h}"
    );
    assert!(!h.contains("<script"), "no scripts at all: {h}");
    assert!(
        !h.contains("http://") && !h.contains("https://"),
        "nothing to fetch: {h}"
    );
}

#[test]
fn html_says_how_many_of_the_flows_failed() {
    let h = html(&suite());
    assert!(
        h.contains(r#"<span class="fail">1</span> of 2 flows failed"#),
        "{h}"
    );
    let mut s = suite();
    s.flows[1].status = FlowStatus::Passed;
    let h = html(&s);
    assert!(h.contains("All 2 flows passed"), "{h}");
    assert!(
        !h.contains("class=\"fail\""),
        "nothing failed, nothing red: {h}"
    );
}

#[test]
fn html_opens_the_failed_flows_and_leaves_the_passed_ones_closed() {
    let h = html(&suite());
    assert!(h.contains(r#"<details class="flow failed" open>"#), "{h}");
    assert!(h.contains(r#"<details class="flow passed">"#), "{h}");
    assert_eq!(h.matches("<details").count(), 2, "one per flow: {h}");
    // The failing step and the words it failed with are on the page without a click.
    assert!(h.contains("Tap on &quot;Pay &amp; go&quot;"), "{h}");
    assert!(
        h.contains(r#"<p class="err">Element not found: &quot;Pay &amp; go&quot;</p>"#),
        "{h}"
    );
}

#[test]
fn html_groups_the_flows_by_status_with_the_failed_ones_first() {
    let h = html(&suite());
    let (failed_at, passed_at) = (h.find(">Failed").unwrap(), h.find(">Passed").unwrap());
    assert!(failed_at < passed_at, "failed first: {h}");
    assert!(
        h.contains(r#"<h2>Failed <span class="count">1</span></h2>"#),
        "{h}"
    );
    assert!(
        h.contains(r#"<h2>Passed <span class="count">1</span></h2>"#),
        "{h}"
    );
    // A group with nothing in it is not a heading over an empty list.
    let mut s = suite();
    s.flows.truncate(1);
    assert!(!html(&s).contains(">Failed"), "{h}");
}

#[test]
fn html_says_so_when_no_flow_ran() {
    let mut s = suite();
    s.flows.clear();
    let h = html(&s);
    assert!(h.contains("No flows ran"), "{h}");
    assert!(!h.contains(r#"class="meter""#), "no bar for nothing: {h}");
}

#[test]
fn the_summary_line_states_the_whole_run_time_and_the_flows_time_beside_it() {
    // 4.2 s for the run, 3.75 s of it inside the flows: connecting and closing are the rest.
    assert_eq!(summary(&suite()), "1/2 Flows Failed in 4.2 s (flows 3.8 s)");
    // A gap under 100 ms is the same tenth of a second: said once.
    let mut s = suite();
    s.wall = Duration::from_millis(3800);
    assert_eq!(summary(&s), "1/2 Flows Failed in 3.8 s");
    let mut s = suite();
    s.flows[1].status = FlowStatus::Passed;
    assert_eq!(summary(&s), "2/2 Flows Passed in 4.2 s (flows 3.8 s)");
    let mut s = suite();
    s.flows.truncate(1);
    s.wall = Duration::from_millis(2500);
    assert_eq!(summary(&s), "1/1 Flow Passed in 2.5 s");
    // A long session reads in minutes, not in 252.3 s.
    s.wall = Duration::from_millis(252_300);
    assert_eq!(summary(&s), "1/1 Flow Passed in 4.2 min (flows 2.5 s)");
}

#[test]
fn allure_writes_one_result_file_per_flow_with_steps_and_labels() {
    let files = allure(&suite(), 1_700_000_000_000);
    assert_eq!(files.len(), 2);
    let (name, text) = &files[0];
    assert!(name.ends_with("-result.json"), "{name}");
    assert_ne!(files[0].0, files[1].0, "each result has its own uuid");
    let v: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(v["name"], "login");
    assert_eq!(v["status"], "passed");
    assert_eq!(v["stage"], "finished");
    assert_eq!(v["start"], 1_700_000_000_000u64);
    assert_eq!(v["stop"], 1_700_000_002_500u64);
    let labels = v["labels"].as_array().unwrap();
    assert!(labels
        .iter()
        .any(|l| l["name"] == "suite" && l["value"] == "Test Suite"));
    assert!(labels
        .iter()
        .any(|l| l["name"] == "tag" && l["value"] == "smoke"));
    assert_eq!(v["steps"][0]["name"], "Tap on \"Sign in\"");
    let failed: serde_json::Value = serde_json::from_str(&files[1].1).unwrap();
    assert_eq!(failed["status"], "failed");
    assert_eq!(
        failed["start"], 1_700_000_002_500u64,
        "flows run one after another"
    );
    assert_eq!(
        failed["statusDetails"]["message"],
        "Element not found: \"Pay & go\""
    );
    assert_eq!(failed["steps"][0]["status"], "failed");
}

#[test]
fn json_and_allure_bytes_stay_the_same() {
    // Keys in sorted order, `statusDetails: {}` without an error: what tools have read so far.
    assert_eq!(
        json(&suite()),
        r#"{"device":"emulator-5554","duration_ms":3750,"failed":1,"flows":[{"artifacts":[],"attempts":1,"duration_ms":2500,"error":null,"file":"flows/login.yaml","name":"login","status":"passed","steps":[{"depth":1,"duration_ms":120,"error":null,"name":"Tap on \"Sign in\"","status":"passed"}],"tags":["smoke"]},{"artifacts":[],"attempts":1,"duration_ms":1250,"error":"Element not found: \"Pay & go\"","file":"flows/checkout.yaml","name":"checkout <cart>","status":"failed","steps":[{"depth":1,"duration_ms":120,"error":"Element not found: \"Pay & go\"","name":"Tap on \"Pay & go\"","status":"failed"}],"tags":[]}],"passed":1,"suite":"Test Suite","wall_ms":4200}"#
    );
    let files = allure(&suite(), 1_700_000_000_000);
    assert_eq!(
        files[0].0,
        "2921e847-941d-e190-3b40-44b6df5054d8-result.json"
    );
    assert_eq!(
        files[0].1,
        r#"{"fullName":"flows/login.yaml","historyId":"1a629402-2949-8f3f-b317-5227b2346b27","labels":[{"name":"suite","value":"Test Suite"},{"name":"host","value":"emulator-5554"},{"name":"framework","value":"miniestro"},{"name":"tag","value":"smoke"}],"name":"login","stage":"finished","start":1700000000000,"status":"passed","statusDetails":{},"steps":[{"name":"Tap on \"Sign in\"","stage":"finished","start":1700000000000,"status":"passed","statusDetails":{},"stop":1700000000120}],"stop":1700000002500,"uuid":"2921e847-941d-e190-3b40-44b6df5054d8"}"#
    );
    assert_eq!(
        files[1].0,
        "bb087f31-1c66-69e3-0001-0541d6dc25c6-result.json"
    );
    assert_eq!(
        files[1].1,
        r#"{"fullName":"flows/checkout.yaml","historyId":"0a7dd8f9-6f98-a370-090d-c4b960d3579f","labels":[{"name":"suite","value":"Test Suite"},{"name":"host","value":"emulator-5554"},{"name":"framework","value":"miniestro"}],"name":"checkout <cart>","stage":"finished","start":1700000002500,"status":"failed","statusDetails":{"message":"Element not found: \"Pay & go\""},"steps":[{"name":"Tap on \"Pay & go\"","stage":"finished","start":1700000002500,"status":"failed","statusDetails":{"message":"Element not found: \"Pay & go\""},"stop":1700000002620}],"stop":1700000003750,"uuid":"bb087f31-1c66-69e3-0001-0541d6dc25c6"}"#
    );
}

#[test]
fn junit_bytes_stay_the_same() {
    // Written into the file as they are made now, not built whole first: the same bytes.
    // HTML is checked by what it shows, not by its bytes: the design changes, the facts do not.
    assert_eq!(
        junit(&suite()),
        r##"<?xml version="1.0" encoding="UTF-8"?>
<testsuites>
  <testsuite name="Test Suite" device="emulator-5554" tests="2" failures="1" time="3.750">
    <testcase id="T-7" name="login" classname="login" time="2.500" status="SUCCESS">
      <properties>
        <property name="tags" value="smoke"/>
      </properties>
    </testcase>
    <testcase id="checkout &lt;cart&gt;" name="checkout &lt;cart&gt;" classname="checkout &lt;cart&gt;" time="1.250" status="ERROR">
      <failure message="Element not found: &quot;Pay &amp; go&quot;">Element not found: &quot;Pay &amp; go&quot;</failure>
    </testcase>
  </testsuite>
</testsuites>
"##
    );
}

#[test]
fn escaping_drops_control_characters_but_newline_and_tab() {
    assert_eq!(escape("plain text"), "plain text");
    assert_eq!(
        escape("a'b\u{1}c\td\ne<f>&\"g\u{1f}"),
        "a&#39;bc\td\ne&lt;f&gt;&amp;&quot;g"
    );
    assert_eq!(escape("café ✓ <"), "café ✓ &lt;");
}

#[test]
fn a_failed_flow_carries_its_attempts_and_artifacts_into_every_report() {
    let mut s = suite();
    s.flows[1].attempts = 2;
    s.flows[1].artifacts = vec!["out/checkout/failure.png".into()];
    let v: serde_json::Value = serde_json::from_str(&json(&s)).unwrap();
    assert_eq!(v["flows"][1]["attempts"], 2);
    assert_eq!(v["flows"][1]["artifacts"][0], "out/checkout/failure.png");
    let x = junit(&s);
    assert!(
        x.contains("<system-out>2 attempts\nout/checkout/failure.png\n</system-out>"),
        "{x}"
    );
    let h = html(&s);
    assert!(
        h.contains(r#"href="file://out/checkout/failure.png""#),
        "{h}"
    );
    assert!(h.contains("2 attempts"), "{h}");
    let plain = json(&suite());
    assert!(!plain.contains("out/checkout/failure.png"), "{plain}");
    assert!(!junit(&suite()).contains("<system-out>"), "nothing to say");
}

fn temp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("miniestro-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn the_failed_list_keeps_the_paths_that_rerun_needs() {
    let dir = temp("failed-list");
    save_failed(&dir, &suite().flows).unwrap();
    assert_eq!(load_failed(&dir).unwrap(), ["flows/checkout.yaml"]);
    let mut clean = suite();
    clean.flows[1].status = FlowStatus::Passed;
    save_failed(&dir, &clean.flows).unwrap();
    let e = load_failed(&dir).unwrap_err();
    assert!(
        e.contains("passed"),
        "a clean run leaves nothing to rerun: {e}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_missing_failed_list_says_which_file_and_what_to_run() {
    let dir = temp("failed-list-missing");
    let e = load_failed(&dir).unwrap_err();
    assert!(e.contains("last-failed.json"), "{e}");
    assert!(e.contains("miniestro test"), "{e}");
}

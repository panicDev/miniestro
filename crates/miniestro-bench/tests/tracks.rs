//! One report from several fields (a platform on a host): each performance metric is a medal
//! event of its own in each field.

use miniestro_bench::podium::{podium_table, Medal};
use miniestro_bench::schedule::Results;
use miniestro_bench::scores::RunRecord;
use miniestro_bench::tracks::{field_scores, Field};
use std::collections::BTreeMap;

fn results(times: &[(&str, f64)]) -> Results {
    let tools: Vec<String> = times.iter().map(|(t, _)| t.to_string()).collect();
    let runs = times
        .iter()
        .flat_map(|(t, s)| {
            (0..3).map(move |i| RunRecord {
                tool: t.to_string(),
                scenario: "launch".into(),
                iteration: i,
                wall_ms: s * 1000.0,
                passed: true,
                ..Default::default()
            })
        })
        .collect();
    Results {
        meta: BTreeMap::new(),
        tools,
        statics: BTreeMap::new(),
        runs,
    }
}

#[test]
fn each_field_scores_every_metric_as_an_event_of_its_own() {
    // miniestro wins launch on Android, maestro on iOS: both show.
    let fields = vec![
        Field {
            name: "Android".into(),
            results: results(&[("miniestro", 1.0), ("maestro", 5.0)]),
        },
        Field {
            name: "iOS".into(),
            results: results(&[("miniestro", 6.0), ("maestro", 2.0)]),
        },
    ];
    let metrics = field_scores(&fields);
    let launch: Vec<_> = metrics
        .iter()
        .filter(|m| m.label.starts_with("App launch"))
        .collect();
    assert_eq!(
        launch.len(),
        2,
        "{:?}",
        metrics.iter().map(|m| &m.label).collect::<Vec<_>>()
    );
    assert!(
        launch.iter().any(|m| m.label.contains("Android"))
            && launch.iter().any(|m| m.label.contains("iOS"))
    );
    assert_ne!(launch[0].key, launch[1].key, "distinct events");
    let tools = vec!["miniestro".to_string(), "maestro".to_string()];
    let gold = |name: &str| {
        let m: Vec<_> = launch
            .iter()
            .filter(|m| m.label.contains(name))
            .map(|m| (*m).clone())
            .collect();
        podium_table(&m, &tools)
            .into_iter()
            .find(|r| r.gold == 1)
            .map(|r| r.tool)
    };
    assert_eq!(gold("Android").as_deref(), Some("miniestro"));
    assert_eq!(gold("iOS").as_deref(), Some("maestro"));
    let _ = Medal::Gold;
}

use miniestro_bench::podium::{Direction, MetricResult};
use miniestro_bench::tracks::relative_times;

fn timed(key: &str, values: &[(&str, Option<f64>)]) -> MetricResult {
    MetricResult {
        key: key.into(),
        label: key.into(),
        group: "Execution".into(),
        unit: "s".into(),
        better: Direction::Lower,
        values: values.iter().map(|(t, v)| (t.to_string(), *v)).collect(),
    }
}

#[test]
fn each_tool_is_timed_against_the_base_over_the_scenarios_both_passed() {
    let tools: Vec<String> = ["miniestro", "maestro", "speedrun"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let metrics = vec![
        timed(
            "android:exec-launch",
            &[
                ("miniestro", Some(1.0)),
                ("maestro", Some(2.0)),
                ("speedrun", Some(1.0)),
            ],
        ),
        timed(
            "android:tam-login_form",
            &[
                ("miniestro", Some(2.0)),
                ("maestro", Some(16.0)),
                ("speedrun", Some(2.0)),
            ],
        ),
        // Not a scenario: a suite's total, and a share of runs passed.
        timed(
            "android:exec-total",
            &[("miniestro", Some(3.0)), ("maestro", Some(300.0))],
        ),
        timed(
            "android:tam-passed",
            &[("miniestro", Some(100.0)), ("maestro", Some(1.0))],
        ),
    ];
    let r: std::collections::BTreeMap<String, Option<f64>> =
        relative_times(&metrics, &tools, "miniestro")
            .into_iter()
            .collect();
    // Geometric mean of 2x and 8x: 4x.
    assert!((r["maestro"].unwrap() - 4.0).abs() < 1e-9, "{r:?}");
    assert!((r["speedrun"].unwrap() - 1.0).abs() < 1e-9);
    assert_eq!(r["miniestro"], Some(1.0));
}

use miniestro_bench::tracks::relative_chart_svg;

#[test]
fn the_readme_chart_is_a_standalone_svg_with_each_tool_named_and_miniestro_marked() {
    let times = vec![
        ("miniestro".to_string(), Some(1.0)),
        ("maestro".to_string(), Some(6.14)),
        ("speedrun".to_string(), None),
    ];
    let svg = relative_chart_svg("Android (Linux runner)", &times, "miniestro");
    assert!(
        svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
        "an image file, not a page fragment"
    );
    for want in [
        "miniestro",
        "maestro",
        "speedrun",
        "6.1×",
        "Android (Linux runner)",
    ] {
        assert!(svg.contains(want), "missing {want}");
    }
    assert!(
        svg.contains("prefers-color-scheme: dark"),
        "readable on GitHub's dark theme"
    );
    assert!(
        svg.contains("class=\"bar base\""),
        "miniestro's bar stands out"
    );
    assert!(
        svg.contains("no scenario passed in common"),
        "a tool without a value says why"
    );
    assert!(
        svg.contains("ui-monospace"),
        "numbers are set in a mono face so they line up"
    );
    assert_eq!(
        svg.matches("class=\"track\"").count(),
        2,
        "a bar of a timed tool has a track to be read against"
    );
    assert_eq!(
        svg.matches("class=\"rule\"").count(),
        1,
        "one hairline under the title, no card"
    );
    assert!(
        !svg.contains("class=\"bg\""),
        "the figure inherits the page, it does not paint a card"
    );
}

use miniestro_bench::tracks::scenario_scores_svg;

#[test]
fn every_scenarios_scores_are_one_chart_a_row_each_the_fastest_marked() {
    let tools: Vec<String> = ["miniestro", "maestro"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut login = timed(
        "ios:tam-login_form",
        &[("miniestro", Some(15.1)), ("maestro", None)],
    );
    login.label = "login_form (iOS (macOS runner))".into();
    let mut launch = timed(
        "ios:exec-launch",
        &[("miniestro", Some(2.0)), ("maestro", Some(1.5))],
    );
    launch.label = "App launch (iOS (macOS runner))".into();
    // Not a scenario: left out.
    let total = timed(
        "ios:exec-total",
        &[("miniestro", Some(3.0)), ("maestro", Some(300.0))],
    );
    let svg = scenario_scores_svg("iOS (macOS runner)", &[launch, login, total], &tools);
    assert!(
        svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
        "an image file"
    );
    for want in [
        "App launch",
        "login_form",
        "miniestro",
        "maestro",
        "15.1 s",
        "1.5 s",
        "iOS (macOS runner)",
    ] {
        assert!(svg.contains(want), "missing {want}: {svg}");
    }
    assert!(
        !svg.contains("(iOS (macOS runner))"),
        "the field is the title, not repeated on every row"
    );
    assert!(!svg.contains("300.0 s"), "only scenarios");
    assert_eq!(
        svg.matches("class=\"cell best\"").count(),
        2,
        "the fastest in each row"
    );
    assert!(svg.contains("✗"), "a tool that passed no run says so");
    assert!(svg.contains("prefers-color-scheme: dark"));
    assert!(
        svg.contains("ui-monospace"),
        "numbers are set in a mono face so they line up"
    );
    assert_eq!(
        svg.matches("class=\"rule\"").count(),
        1,
        "a rule separates the headers from the rows"
    );
    assert!(
        !svg.contains("class=\"bg\""),
        "the figure inherits the page, it does not paint a card"
    );
}

#[test]
fn a_flow_in_two_app_suites_is_named_with_its_suite() {
    let tools: Vec<String> = vec!["miniestro".into()];
    let mut app = timed("ios:app-gestures", &[("miniestro", Some(17.8))]);
    app.label = "gestures (iOS)".into();
    let mut tam = timed("ios:tam-gestures", &[("miniestro", Some(9.8))]);
    tam.label = "gestures (iOS)".into();
    let svg = scenario_scores_svg("iOS", &[app, tam], &tools);
    assert!(
        svg.contains(">app/gestures<") && svg.contains(">tam/gestures<"),
        "{svg}"
    );
}

#[test]
fn a_web_flow_is_a_scenario_in_both_charts() {
    let tools: Vec<String> = ["miniestro", "maestro"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut login = timed(
        "chrome:web-login_form",
        &[("miniestro", Some(2.0)), ("maestro", Some(8.0))],
    );
    login.label = "login_form (Chrome)".into();
    let metrics = vec![
        login,
        // A suite's total and share passed are not scenarios.
        timed(
            "chrome:web-total",
            &[("miniestro", Some(2.0)), ("maestro", Some(800.0))],
        ),
        timed(
            "chrome:web-passed",
            &[("miniestro", Some(100.0)), ("maestro", Some(50.0))],
        ),
    ];
    let r: std::collections::BTreeMap<String, Option<f64>> =
        relative_times(&metrics, &tools, "miniestro")
            .into_iter()
            .collect();
    assert_eq!(r["maestro"], Some(4.0));
    let svg = scenario_scores_svg("Chrome", &metrics, &tools);
    assert!(
        svg.contains(">login_form<") && svg.contains("8.0 s"),
        "{svg}"
    );
    assert!(
        !svg.contains("800.0 s") && !svg.contains("50.0 s"),
        "only scenarios: {svg}"
    );
}

#[test]
fn a_web_field_is_named_by_its_browser_screen_and_runner() {
    use miniestro_bench::rivals::Browser;
    use miniestro_bench::tracks::{web_field_name, web_readme_section};
    // Chrome's as the README already names them.
    assert_eq!(
        web_field_name(Browser::Chrome, "desktop", "linux"),
        "Chrome (Linux runner)"
    );
    assert_eq!(
        web_field_name(Browser::Chrome, "pixel-7", "windows"),
        "Chrome as a Pixel 7 (Windows runner)"
    );
    assert_eq!(
        web_field_name(Browser::Firefox, "desktop", "macos"),
        "Firefox (macOS runner)"
    );
    assert_eq!(
        web_field_name(Browser::Firefox, "pixel-7", "linux"),
        "Firefox as a Pixel 7 (Linux runner)"
    );
    assert_eq!(
        web_field_name(Browser::Firefox, "desktop", "freebsd"),
        "Firefox (freebsd runner)"
    );
    // Each browser's README sections: Chrome's the ones there are.
    assert_eq!(web_readme_section(Browser::Chrome, "desktop"), "web");
    assert_eq!(web_readme_section(Browser::Chrome, "pixel-7"), "web-phone");
    assert_eq!(web_readme_section(Browser::Firefox, "desktop"), "firefox");
    assert_eq!(
        web_readme_section(Browser::Firefox, "pixel-7"),
        "firefox-phone"
    );
}

#[test]
fn a_readme_field_can_be_given_as_browser_screen_and_runner() {
    use miniestro_bench::tracks::field_spec_name;
    assert_eq!(
        field_spec_name("firefox:pixel-7:linux"),
        "Firefox as a Pixel 7 (Linux runner)"
    );
    assert_eq!(
        field_spec_name("chrome:desktop:windows"),
        "Chrome (Windows runner)"
    );
    // Anything else is the field's name as written.
    assert_eq!(
        field_spec_name("Chrome (Linux runner)"),
        "Chrome (Linux runner)"
    );
    assert_eq!(
        field_spec_name("safari:desktop:macos"),
        "safari:desktop:macos"
    );
    assert_eq!(field_spec_name("firefox:desktop"), "firefox:desktop");
}

/// A Windows runner's results: miniestro's Linux build (in WSL) as miniestro, its native Windows
/// build as the supplement miniestro-windows, as the harness records them.
fn windows_results() -> Results {
    let mut r = results(&[("miniestro", 38.35), ("maestro", 37.30)]);
    r.runs.extend((0..3).map(|i| RunRecord {
        tool: "miniestro-windows".into(),
        scenario: "launch".into(),
        iteration: i,
        wall_ms: 37_010.0,
        passed: true,
        ..Default::default()
    }));
    let info = |bytes: f64, v: &str| miniestro_bench::scores::StaticFigures {
        install_bytes: Some(bytes),
        version: v.into(),
    };
    r.statics.insert(
        "miniestro".into(),
        info(2_375_496.0, "miniestro 0.1.0 (linux)"),
    );
    r.statics.insert(
        "miniestro-windows".into(),
        info(2_371_584.0, "miniestro 0.1.0 (windows)"),
    );
    r.meta.insert(
        "Where each tool ran".into(),
        "speedrun (which runs on macOS/Linux only) and miniestro's Linux build (a supplement, not scored) in WSL (Ubuntu-24.04); Maestro (Java 17) and miniestro natively on Windows. All drive the same emulator through the same Windows adb server.".into(),
    );
    r
}

#[test]
fn on_windows_the_native_build_is_the_fields_miniestro() {
    // Every other tool runs natively on the Windows runner; miniestro's native build does too.
    let field = Field::new("Android (Windows runner)", windows_results());
    let r = &field.results;
    assert!(
        r.runs
            .iter()
            .filter(|x| x.tool == "miniestro")
            .all(|x| x.wall_ms == 37_010.0),
        "miniestro's runs are the native build's"
    );
    assert!(!r.runs.iter().any(|x| x.tool == "miniestro-windows"));
    assert_eq!(
        r.runs.iter().filter(|x| x.tool == "miniestro-wsl").count(),
        3,
        "the WSL build's runs kept, under a name of their own"
    );
    assert!(
        !r.tools.contains(&"miniestro-wsl".to_string()),
        "and in no medal table"
    );
    assert_eq!(r.statics["miniestro"].version, "miniestro 0.1.0 (windows)");
    assert_eq!(
        r.statics["miniestro-wsl"].version,
        "miniestro 0.1.0 (linux)"
    );
    assert!(!r.statics.contains_key("miniestro-windows"));
    assert!(
        r.meta["Scored build"].contains("native Windows build"),
        "{:?}",
        r.meta
    );
    let launch: Vec<_> = field_scores(std::slice::from_ref(&field))
        .into_iter()
        .filter(|m| m.label.starts_with("App launch"))
        .collect();
    assert_eq!(launch[0].values["miniestro"], Some(37.01));
    let gold = podium_table(&launch, &r.tools)
        .into_iter()
        .find(|t| t.gold == 1)
        .map(|t| t.tool);
    assert_eq!(
        gold.as_deref(),
        Some("miniestro"),
        "37.01 s against maestro's 37.30 s"
    );
}

#[test]
fn the_windows_field_says_where_its_miniestro_ran_as_a_new_run_would() {
    use miniestro_bench::rivals::{where_tools_ran, BenchHost, Platform};
    let field = Field::new("Android (Windows runner)", windows_results());
    let now = where_tools_ran(
        &BenchHost::WindowsWsl {
            distro: "Ubuntu-24.04".into(),
        },
        Platform::Android,
    );
    assert_eq!(field.results.meta["Where each tool ran"], now);
    assert!(
        now.contains("miniestro natively on Windows") && !now.contains("miniestro and speedrun"),
        "{now}"
    );
}

#[test]
fn a_windows_run_of_the_native_build_without_the_wsl_one_still_scores_it() {
    // `--tools miniestro-windows,maestro`: the results' tools list no miniestro.
    let mut r = windows_results();
    r.runs.retain(|x| x.tool != "miniestro");
    r.tools.retain(|t| t != "miniestro");
    let field = Field::new("Android (Windows runner)", r);
    assert_eq!(field.results.tools, ["miniestro", "maestro"]);
    assert_eq!(
        field
            .results
            .runs
            .iter()
            .filter(|x| x.tool == "miniestro")
            .count(),
        3
    );
}

#[test]
fn a_field_with_no_native_windows_build_is_scored_as_it_was() {
    let r = results(&[("miniestro", 1.0), ("maestro", 5.0)]);
    let field = Field::new("Android (Linux runner)", r.clone());
    assert_eq!(field.name, "Android (Linux runner)");
    assert_eq!(
        serde_json::to_string(&field.results).unwrap(),
        serde_json::to_string(&r).unwrap()
    );
    // Scoring it twice changes nothing more.
    let twice = Field::new(
        "Android (Windows runner)",
        Field::new("Android (Windows runner)", windows_results()).results,
    );
    assert_eq!(
        twice
            .results
            .runs
            .iter()
            .filter(|x| x.tool == "miniestro" && x.wall_ms == 37_010.0)
            .count(),
        3
    );
}

//! Suite reports: JUnit XML in Maestro's shape (CI systems read it), JSON for tools, Allure
//! results, and a self-contained HTML page for people.

use crate::runner::{FlowStatus, StepResult, StepStatus};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct FlowReport {
    pub name: String,
    pub file: String,
    pub status: FlowStatus,
    pub duration: Duration,
    pub error: Option<String>,
    pub steps: Vec<StepResult>,
    pub tags: Vec<String>,
    /// How many times the flow ran: more than one when `--retries` retried it.
    pub attempts: u32,
    /// What was saved to show the failure: the screenshot and the screen's nodes.
    pub artifacts: Vec<String>,
    pub properties: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct SuiteReport {
    pub name: String,
    pub device: String,
    /// The run's own clock: what a user waits for, connecting and closing included.
    pub wall: Duration,
    pub flows: Vec<FlowReport>,
}

impl SuiteReport {
    pub fn passed(&self) -> usize {
        self.flows
            .iter()
            .filter(|f| f.status == FlowStatus::Passed)
            .count()
    }
    pub fn failed(&self) -> usize {
        self.flows.len() - self.passed()
    }
    /// The flows' own time. Shorter than [`Self::wall`] by whatever connecting, installing and
    /// closing took.
    pub fn duration(&self) -> Duration {
        self.flows.iter().map(|f| f.duration).sum()
    }
}

/// The run's last line: how many flows passed or failed, and how long the whole run took, with
/// the flows' own time beside it when the run spent a tenth of a second or more outside them.
pub fn summary(s: &SuiteReport) -> String {
    let (total, failed, wall) = (s.flows.len(), s.failed(), s.wall);
    let plural = if total == 1 { "" } else { "s" };
    let head = if failed == 0 {
        format!(
            "{total}/{total} Flow{plural} Passed in {}",
            ShortDuration(wall)
        )
    } else {
        format!(
            "{failed}/{total} Flow{plural} Failed in {}",
            ShortDuration(wall)
        )
    };
    if wall.saturating_sub(s.duration()).as_millis() < 100 {
        return head;
    }
    format!("{head} (flows {})", ShortDuration(s.duration()))
}

/// A duration as the run shows it: milliseconds under a second, seconds under a minute, else
/// minutes (a suite of 30 flows takes minutes, and 252.3 s is a number to divide in your head).
pub struct ShortDuration(pub Duration);

impl std::fmt::Display for ShortDuration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.0.as_millis() < 1000 {
            write!(f, "{} ms", self.0.as_millis())
        } else if self.0.as_secs() < 60 {
            write!(f, "{:.1} s", self.0.as_secs_f64())
        } else {
            write!(f, "{:.1} min", self.0.as_secs_f64() / 60.0)
        }
    }
}

/// `s` with XML/HTML's special characters escaped and control characters (but newline and
/// tab) dropped, written straight into the output: plain runs go out as they are.
pub struct Esc<'a>(pub &'a str);

impl std::fmt::Display for Esc<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut plain = 0;
        for (i, c) in self.0.char_indices() {
            let with = match c {
                '&' => "&amp;",
                '<' => "&lt;",
                '>' => "&gt;",
                '"' => "&quot;",
                '\'' => "&#39;",
                c if (c as u32) < 0x20 && c != '\n' && c != '\t' => "",
                _ => continue,
            };
            f.write_str(&self.0[plain..i])?;
            f.write_str(with)?;
            plain = i + 1;
        }
        f.write_str(&self.0[plain..])
    }
}

pub fn escape(s: &str) -> String {
    Esc(s).to_string()
}

pub fn junit(s: &SuiteReport) -> String {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites>\n");
    let _ = writeln!(
        x,
        r#"  <testsuite name="{}" device="{}" tests="{}" failures="{}" time="{:.3}">"#,
        Esc(&s.name),
        Esc(&s.device),
        s.flows.len(),
        s.failed(),
        s.duration().as_secs_f64()
    );
    for f in &s.flows {
        let id = f.properties.get("junitId").unwrap_or(&f.name);
        let class = f.properties.get("junitClassname").unwrap_or(&f.name);
        let status = if f.status == FlowStatus::Passed {
            "SUCCESS"
        } else {
            "ERROR"
        };
        let _ = writeln!(
            x,
            r#"    <testcase id="{}" name="{}" classname="{}" time="{:.3}" status="{status}">"#,
            Esc(id),
            Esc(&f.name),
            Esc(class),
            f.duration.as_secs_f64()
        );
        let tags = (!f.tags.is_empty()).then(|| f.tags.join(", "));
        let mut props = f
            .properties
            .iter()
            .filter(|(k, _)| *k != "junitId" && *k != "junitClassname")
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .chain(tags.as_deref().map(|t| ("tags", t)))
            .peekable();
        if props.peek().is_some() {
            x.push_str("      <properties>\n");
            for (k, v) in props {
                let _ = writeln!(
                    x,
                    r#"        <property name="{}" value="{}"/>"#,
                    Esc(k),
                    Esc(v)
                );
            }
            x.push_str("      </properties>\n");
        }
        if let Some(e) = &f.error {
            let _ = writeln!(
                x,
                r#"      <failure message="{}">{}</failure>"#,
                Esc(e),
                Esc(e)
            );
        }
        if !f.artifacts.is_empty() || f.attempts > 1 {
            let mut note = String::new();
            if f.attempts > 1 {
                let _ = writeln!(note, "{} attempts", f.attempts);
            }
            for a in &f.artifacts {
                let _ = writeln!(note, "{a}");
            }
            let _ = writeln!(x, "      <system-out>{}</system-out>", Esc(&note));
        }
        x.push_str("    </testcase>\n");
    }
    x.push_str("  </testsuite>\n</testsuites>\n");
    x
}

fn status_name(s: StepStatus) -> &'static str {
    match s {
        StepStatus::Passed => "passed",
        StepStatus::Failed => "failed",
        StepStatus::Warned => "warned",
        StepStatus::Skipped => "skipped",
    }
}

// The JSON and Allure files are written from these, which borrow from the report: no
// serde_json::Value tree built and walked again. Fields are in sorted order, the order the
// Value maps printed them in, so the files stay byte for byte the same.

#[derive(Serialize)]
struct Details<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'a str>,
}

#[derive(Serialize)]
struct Label<'a> {
    name: &'static str,
    value: &'a str,
}

#[derive(Serialize)]
struct AllureStep<'a> {
    name: &'a str,
    stage: &'static str,
    start: u64,
    status: &'static str,
    #[serde(rename = "statusDetails")]
    status_details: Details<'a>,
    stop: u64,
}

#[derive(Serialize)]
struct AllureResult<'a> {
    #[serde(rename = "fullName")]
    full_name: &'a str,
    #[serde(rename = "historyId")]
    history_id: String,
    labels: Vec<Label<'a>>,
    name: &'a str,
    stage: &'static str,
    start: u64,
    status: &'static str,
    #[serde(rename = "statusDetails")]
    status_details: Details<'a>,
    steps: Vec<AllureStep<'a>>,
    stop: u64,
    uuid: &'a str,
}

/// Allure results: one `<uuid>-result.json` per flow, as (file name, contents). Flows ran one
/// after another from `started_ms` (Unix milliseconds).
pub fn allure(s: &SuiteReport, started_ms: u64) -> Vec<(String, String)> {
    let mut at = started_ms;
    s.flows
        .iter()
        .enumerate()
        .map(|(n, f)| {
            let start = at;
            let stop = start + f.duration.as_millis() as u64;
            at = stop;
            let mut step_at = start;
            let steps = f
                .steps
                .iter()
                .map(|st| {
                    let begin = step_at;
                    step_at += st.duration.as_millis() as u64;
                    AllureStep {
                        name: &st.name,
                        stage: "finished",
                        start: begin,
                        status: allure_status(st.status),
                        status_details: Details {
                            message: st.error.as_deref(),
                        },
                        stop: step_at,
                    }
                })
                .collect();
            let mut labels = vec![
                Label {
                    name: "suite",
                    value: &s.name,
                },
                Label {
                    name: "host",
                    value: &s.device,
                },
                Label {
                    name: "framework",
                    value: "miniestro",
                },
            ];
            labels.extend(f.tags.iter().map(|t| Label {
                name: "tag",
                value: t,
            }));
            let uuid = uuid_from(&format!("{started_ms}/{n}/{}", f.file));
            let result = AllureResult {
                full_name: &f.file,
                history_id: uuid_from(&f.file),
                labels,
                name: &f.name,
                stage: "finished",
                start,
                status: if f.status == FlowStatus::Passed {
                    "passed"
                } else {
                    "failed"
                },
                status_details: Details {
                    message: f.error.as_deref(),
                },
                steps,
                stop,
                uuid: &uuid,
            };
            (
                format!("{uuid}-result.json"),
                serde_json::to_string(&result).unwrap(),
            )
        })
        .collect()
}

fn allure_status(s: StepStatus) -> &'static str {
    match s {
        StepStatus::Failed => "failed",
        StepStatus::Skipped => "skipped",
        // An optional step that failed did not fail the flow.
        StepStatus::Passed | StepStatus::Warned => "passed",
    }
}

/// A stable UUID-shaped id for `key`.
fn uuid_from(key: &str) -> String {
    use std::hash::{Hash, Hasher};
    let half = |salt: u8| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (salt, key).hash(&mut h);
        h.finish()
    };
    let hex = format!("{:016x}{:016x}", half(1), half(2));
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

#[derive(Serialize)]
struct JsonStep<'a> {
    depth: usize,
    duration_ms: u64,
    error: &'a Option<String>,
    name: &'a str,
    status: &'static str,
}

#[derive(Serialize)]
struct JsonFlow<'a> {
    artifacts: &'a [String],
    attempts: u32,
    duration_ms: u64,
    error: &'a Option<String>,
    file: &'a str,
    name: &'a str,
    status: &'static str,
    steps: Vec<JsonStep<'a>>,
    tags: &'a [String],
}

#[derive(Serialize)]
struct JsonSuite<'a> {
    device: &'a str,
    duration_ms: u64,
    failed: usize,
    flows: Vec<JsonFlow<'a>>,
    passed: usize,
    suite: &'a str,
    wall_ms: u64,
}

pub fn json(s: &SuiteReport) -> String {
    let flows = s
        .flows
        .iter()
        .map(|f| JsonFlow {
            artifacts: &f.artifacts,
            attempts: f.attempts,
            duration_ms: f.duration.as_millis() as u64,
            error: &f.error,
            file: &f.file,
            name: &f.name,
            status: if f.status == FlowStatus::Passed {
                "passed"
            } else {
                "failed"
            },
            steps: f
                .steps
                .iter()
                .map(|st| JsonStep {
                    depth: st.depth,
                    duration_ms: st.duration.as_millis() as u64,
                    error: &st.error,
                    name: &st.name,
                    status: status_name(st.status),
                })
                .collect(),
            tags: &f.tags,
        })
        .collect();
    serde_json::to_string(&JsonSuite {
        device: &s.device,
        duration_ms: s.duration().as_millis() as u64,
        failed: s.failed(),
        flows,
        passed: s.passed(),
        suite: &s.name,
        wall_ms: s.wall.as_millis() as u64,
    })
    .unwrap()
}

/// The page's look: warm paper, one plum accent, state told by ink and a mark, never by a badge.
/// Colours are OKLCH picked and checked for contrast, written as hex so any browser reads them.
const HTML_CSS: &str = r##"
:root{color-scheme:light dark;--paper:#faf9f6;--sunk:#f4f2ee;--ink:#221f19;--muted:#5e5a55;--line:#dad7d2;--pass:#156f41;--fail:#ac3031;--accent:#71426d;--tint:#ffeeeb;--sans:system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;--mono:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}
@media (prefers-color-scheme:dark){:root{--paper:#161310;--sunk:#211d1a;--ink:#eae7e4;--muted:#a39d98;--line:#3c3731;--pass:#6cd092;--fail:#f47a79;--accent:#d297cc;--tint:#321e1d}}
*{box-sizing:border-box}
body{margin:0;background:var(--paper);color:var(--ink);font:16px/1.55 var(--sans);-webkit-font-smoothing:antialiased}
.page{max-width:1040px;margin:0 auto;padding:44px 28px 96px}
.kicker{margin:0 0 18px;font:600 11px/1 var(--mono);letter-spacing:.14em;text-transform:uppercase;color:var(--muted)}
h1{margin:0 0 14px;font-size:30px;line-height:1.15;font-weight:600;letter-spacing:-.02em;max-width:26ch}
.fail{color:var(--fail)}.pass{color:var(--pass)}
.meta{display:flex;flex-wrap:wrap;gap:2px 16px;margin:0;font:13px/1.5 var(--mono);color:var(--muted)}
.meta .dev{color:var(--ink)}
.meter{display:flex;height:3px;margin:28px 0 0;background:var(--line);border-radius:2px;overflow:hidden}
.meter .m-pass{background:var(--pass)}.meter .m-fail{background:var(--fail)}
.empty{margin:56px 0;font-size:15px;color:var(--muted)}
section{margin-top:52px}
h2{display:flex;gap:9px;align-items:baseline;margin:0 0 2px;padding-bottom:10px;font:600 11px/1 var(--mono);letter-spacing:.14em;text-transform:uppercase;color:var(--muted)}
h2 .count{color:var(--ink);font-size:12px}
details.flow{border-top:1px solid var(--line)}
details.flow>summary{display:grid;grid-template-columns:1.6em minmax(0,1fr) auto auto 1.2em;gap:0 14px;align-items:baseline;padding:11px 6px;cursor:pointer;list-style:none}
summary::-webkit-details-marker{display:none}
summary:hover{background:var(--sunk)}
summary:focus-visible{outline:2px solid var(--accent);outline-offset:-2px;border-radius:6px}
details.flow.failed[open]>summary{background:var(--tint)}
.mark{font:600 13px/1 var(--mono);text-align:center}
.failed>.mark,li.failed>.mark{color:var(--fail)}
.passed>.mark{color:var(--pass)}
.warned>.mark{color:var(--accent)}
.skipped>.mark,li.passed>.mark{color:var(--muted)}
.label{display:flex;flex-direction:column;gap:1px;min-width:0}
.name{font-size:14.5px;font-weight:500;overflow-wrap:anywhere}
.file{font:12px/1.4 var(--mono);color:var(--muted);overflow-wrap:anywhere}
.tags{font:11px/1 var(--mono);letter-spacing:.06em;color:var(--muted);white-space:nowrap}
.dur{font:13px/1 var(--mono);font-variant-numeric:tabular-nums;color:var(--muted);text-align:right;white-space:nowrap}
.caret{font:13px/1 var(--mono);color:var(--muted);text-align:right}
ol.steps{list-style:none;margin:0;padding:8px 6px 18px;background:var(--sunk)}
.failed .steps{background:var(--tint)}
li.step{display:grid;grid-template-columns:1.6em minmax(0,1fr) auto;gap:0 14px;align-items:baseline;padding:5px 0;font:13px/1.5 var(--mono)}
.sname{overflow-wrap:anywhere}
li.failed .sname{color:var(--fail);font-weight:500}
.err{grid-column:2;margin:4px 0 2px;font:12.5px/1.6 var(--mono);color:var(--fail);white-space:pre-wrap;overflow-wrap:anywhere}
@media (max-width:640px){.page{padding:28px 16px 64px}h1{font-size:24px}.file,.tags{display:none}}
@media print{:root{color-scheme:light;--paper:#fff;--sunk:#f4f2ee;--ink:#221f19;--muted:#5e5a55;--line:#dad7d2;--pass:#156f41;--fail:#ac3031;--accent:#71426d;--tint:#ffeeeb}.page{max-width:none;padding:0}details.flow{break-inside:avoid}summary{break-after:avoid}}
"##;

/// The word to go with a number of flows.
fn flows(n: usize) -> &'static str {
    if n == 1 {
        "flow"
    } else {
        "flows"
    }
}

/// One flow's row: closed for a pass, open with its steps for a failure.
fn html_flow(h: &mut String, f: &FlowReport) {
    let state = if f.status == FlowStatus::Passed {
        "passed"
    } else {
        "failed"
    };
    let (open, mark) = if state == "passed" {
        ("", "✓")
    } else {
        (" open", "✗")
    };
    let tags = f.tags.join(" ");
    let _ = write!(
        h,
        r#"<details class="flow {state}"{open}><summary><span class="mark" aria-hidden="true">{mark}</span><span class="label" title="{file}"><span class="name">{name}</span><span class="file">{file}</span></span><span class="tags">{tags}</span><span class="dur">{dur}</span><span class="caret" aria-hidden="true">{caret}</span></summary>"#,
        caret = if open.is_empty() { "▸" } else { "▾" },
        file = Esc(&f.file),
        name = Esc(&f.name),
        tags = Esc(&tags),
        dur = ShortDuration(f.duration)
    );
    if !f.steps.is_empty() {
        h.push_str("<ol class=\"steps\">");
        for st in &f.steps {
            let state = status_name(st.status);
            let mark = match st.status {
                StepStatus::Passed => "✓",
                StepStatus::Failed => "✗",
                StepStatus::Warned => "!",
                StepStatus::Skipped => "–",
            };
            let _ = write!(
                h,
                r#"<li class="step {state}" style="margin-left:{}px"><span class="mark" aria-hidden="true">{mark}</span><span class="sname">{name}</span><span class="dur">{dur}</span>"#,
                18 * st.depth.saturating_sub(1),
                name = Esc(&st.name),
                dur = ShortDuration(st.duration)
            );
            if let Some(e) = &st.error {
                let _ = write!(h, r#"<p class="err">{}</p>"#, Esc(e));
            }
            h.push_str("</li>");
        }
        h.push_str("</ol>");
    }
    if !f.artifacts.is_empty() || f.attempts > 1 {
        h.push_str("<p class=\"art\">");
        if f.attempts > 1 {
            let _ = write!(h, "{} attempts. ", f.attempts);
        }
        for (n, a) in f.artifacts.iter().enumerate() {
            if n > 0 {
                h.push_str(" | ");
            }
            let name = std::path::Path::new(a)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| a.clone());
            let _ = write!(h, r#"<a href="file://{}">{}</a>"#, Esc(a), Esc(&name));
        }
        h.push_str("</p>");
    }
    h.push_str("</details>\n");
}

/// One heading over the flows in one state, and those flows; nothing at all when there are none.
fn html_group(h: &mut String, title: &str, flows: &[&FlowReport]) {
    if flows.is_empty() {
        return;
    }
    let _ = write!(
        h,
        r#"<section><h2>{title} <span class="count">{}</span></h2>"#,
        flows.len()
    );
    for f in flows {
        html_flow(h, f);
    }
    h.push_str("</section>\n");
}

pub fn html(s: &SuiteReport) -> String {
    let (passed, failed, total) = (s.passed(), s.failed(), s.flows.len());
    let mut h = String::new();
    let _ = write!(
        h,
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{name}</title>
<style>{HTML_CSS}</style></head><body><div class="page">
<p class="kicker">{name}</p>
<h1>{verdict}</h1>
<p class="meta"><span class="dev">{device}</span><span>{wall}</span><span>flows {sum}</span></p>
"#,
        name = Esc(&s.name),
        verdict = if total == 0 {
            "No flows ran".to_string()
        } else if failed == 0 {
            format!("All {total} {} passed", flows(total))
        } else {
            format!(
                r#"<span class="fail">{failed}</span> of {total} {} failed"#,
                flows(total)
            )
        },
        device = Esc(&s.device),
        wall = ShortDuration(s.wall),
        sum = ShortDuration(s.duration())
    );
    if total > 0 {
        let _ = write!(
            h,
            r#"<div class="meter" role="img" aria-label="{passed} passed, {failed} failed"><span class="m-pass" style="flex:{passed} 0 0"></span><span class="m-fail" style="flex:{failed} 0 0"></span></div>"#
        );
    }
    let of = |state: FlowStatus| -> Vec<&FlowReport> {
        s.flows.iter().filter(|f| f.status == state).collect()
    };
    if total == 0 {
        h.push_str(r#"<p class="empty">No flows ran. Nothing was selected, or every flow was left out by its tags.</p>"#);
    }
    html_group(&mut h, "Failed", &of(FlowStatus::Failed));
    html_group(&mut h, "Passed", &of(FlowStatus::Passed));
    h.push_str("</div></body></html>\n");
    h
}

/// `~/.miniestro`: a run's debug output folders and the failed flows of the last run.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".miniestro")
}

/// Where a run leaves the flow files that failed, for `--failed`.
pub fn failed_path(root: &Path) -> PathBuf {
    root.join("last-failed.json")
}

/// Record the flow files that failed under `root`, so the next `--failed` reruns them. Written
/// even when nothing failed: an empty list clears the run before.
pub fn save_failed(root: &Path, flows: &[FlowReport]) -> std::io::Result<()> {
    let files: Vec<&str> = flows
        .iter()
        .filter(|f| f.status == FlowStatus::Failed && !f.file.is_empty())
        .map(|f| f.file.as_str())
        .collect();
    std::fs::create_dir_all(root)?;
    let body = serde_json::to_string(&files).unwrap_or_else(|_| "[]".into());
    std::fs::write(failed_path(root), body)
}

/// The flow files the last run under `root` left failing. An error says what to run instead:
/// a first run, or one that passed, has nothing to rerun.
pub fn load_failed(root: &Path) -> Result<Vec<String>, String> {
    let path = failed_path(root);
    let text = std::fs::read_to_string(&path).map_err(|_| {
        format!(
            "no failed flows recorded in {} (run miniestro test once first)",
            path.display()
        )
    })?;
    let files: Vec<String> = serde_json::from_str(&text)
        .map_err(|e| format!("{} is not a list of flows: {e}", path.display()))?;
    if files.is_empty() {
        return Err(format!(
            "the last run recorded in {} passed (run miniestro test to run every flow)",
            path.display()
        ));
    }
    Ok(files)
}

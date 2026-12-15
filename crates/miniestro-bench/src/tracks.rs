//! A report from several fields: a field is one platform on one kind of host (Android on a
//! Linux runner, Android on a Windows runner, iOS on a Mac), with its own results. Each
//! performance metric is a medal event of its own in each field, so a tool that wins on one
//! platform and not another shows both.

use crate::podium::MetricResult;
use crate::scores::compute_scores;
use crate::schedule::Results;
use crate::rivals::Browser;

pub struct Field {
    pub name: String,
    pub results: Results,
}

impl Field {
    /// A field from its results, scored as the README scores it: on a Windows runner, with
    /// miniestro's native Windows build as its miniestro ([`crate::schedule::native_windows_scored`]).
    pub fn new(name: &str, results: Results) -> Field {
        Field {
            name: name.to_string(),
            results: crate::schedule::native_windows_scored(results),
        }
    }
}

/// A field's name as a file name: "Android (Linux runner)" is android-linux-runner.
pub fn slug(name: &str) -> String {
    let dashed: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    dashed
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// A web field's name, from its browser, its screen (`desktop`, or a phone of
/// bench/web/phones.json: `pixel-7`) and its runner (`linux`, `windows`, `macos`), as
/// web-bench.yml's jobs have them: "Chrome (Linux runner)", "Firefox as a Pixel 7 (macOS runner)".
pub fn web_field_name(browser: Browser, screen: &str, system: &str) -> String {
    let runner = match system {
        "linux" => "Linux",
        "windows" => "Windows",
        "macos" => "macOS",
        other => other,
    };
    match screen {
        "desktop" => format!("{} ({runner} runner)", browser.name()),
        phone => {
            // pixel-7 is "Pixel 7".
            let words: Vec<String> = phone
                .split('-')
                .map(|w| {
                    let mut c = w.chars();
                    c.next()
                        .map(|f| f.to_uppercase().chain(c).collect())
                        .unwrap_or_default()
                })
                .collect();
            format!(
                "{} as a {} ({runner} runner)",
                browser.name(),
                words.join(" ")
            )
        }
    }
}

/// The README section a web field's results go in (`miniestro-bench readme --section`): Chrome's
/// `web` and `web-phone`, Firefox's `firefox` and `firefox-phone`.
pub fn web_readme_section(browser: Browser, screen: &str) -> String {
    let base = match browser {
        Browser::Chrome => "web",
        Browser::Firefox => "firefox",
    };
    if screen == "desktop" {
        base.to_string()
    } else {
        format!("{base}-phone")
    }
}

/// A `readme --field` name: `<browser>:<screen>:<runner>` (`firefox:pixel-7:linux`) is that web
/// field's [`web_field_name`]; anything else is the name as written.
pub fn field_spec_name(spec: &str) -> String {
    let parts: Vec<&str> = spec.split(':').collect();
    match parts[..] {
        [browser, screen, system] => match Browser::named(browser) {
            Some(b) => web_field_name(b, screen, system),
            None => spec.to_string(),
        },
        _ => spec.to_string(),
    }
}

/// Every tool in any field, in the order they first appear.
pub fn all_tools(fields: &[Field]) -> Vec<String> {
    let mut tools: Vec<String> = Vec::new();
    for t in fields.iter().flat_map(|f| &f.results.tools) {
        if !tools.contains(t) {
            tools.push(t.clone());
        }
    }
    tools
}

/// Every field's performance metrics, each keyed and labelled by its field.
pub fn field_scores(fields: &[Field]) -> Vec<MetricResult> {
    fields
        .iter()
        .flat_map(|f| {
            let slug = slug(&f.name);
            compute_scores(&f.results.runs, &f.results.statics, &f.results.tools)
                .into_iter()
                .map(move |mut m| {
                    m.key = format!("{slug}:{}", m.key);
                    m.label = format!("{} ({})", m.label, f.name);
                    m
                })
        })
        .collect()
}

/// A per-scenario time (an Execution scenario's, or one app or web flow's), not a total or a share.
fn is_scenario_time(m: &MetricResult) -> bool {
    let key = m.key.rsplit(':').next().unwrap_or(&m.key);
    let flow = ["app-", "tam-", "web-"].iter().any(|p| key.starts_with(p))
        && !key.ends_with("-total")
        && !key.ends_with("-passed");
    m.unit == "s" && (flow || (key.starts_with("exec-") && key != "exec-total"))
}

/// How long each tool takes against `base`: the geometric mean, over the scenarios both
/// passed, of the tool's time over the base's (4.0 is four times as long). `None` for a tool
/// with no scenario in common with it.
pub fn relative_times(
    metrics: &[MetricResult],
    tools: &[String],
    base: &str,
) -> Vec<(String, Option<f64>)> {
    tools
        .iter()
        .map(|t| {
            let logs: Vec<f64> = metrics
                .iter()
                .filter(|m| is_scenario_time(m))
                .filter_map(|m| {
                    match (
                        m.values.get(t).copied().flatten(),
                        m.values.get(base).copied().flatten(),
                    ) {
                        (Some(v), Some(b)) if v > 0.0 && b > 0.0 => Some((v / b).ln()),
                        _ => None,
                    }
                })
                .collect();
            let mean =
                (!logs.is_empty()).then(|| (logs.iter().sum::<f64>() / logs.len() as f64).exp());
            (t.clone(), mean)
        })
        .collect()
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A field's README chart: one bar per tool, its time against `base`'s (from
/// [`relative_times`]), fastest first, the base's bar in the accent and the others neutral.
/// An image of its own (GitHub shows a README's SVG as an image), readable in light and dark.
pub fn relative_chart_svg(field: &str, times: &[(String, Option<f64>)], base: &str) -> String {
    use std::fmt::Write;
    let mut rows: Vec<&(String, Option<f64>)> = times.iter().collect();
    rows.sort_by(|a, b| match (a.1, b.1) {
        (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.0.cmp(&b.0),
    });
    let max = rows.iter().filter_map(|r| r.1).fold(1.0_f64, f64::max);
    // Inset from its own background: an image follows the system's theme, not the page's, so
    // it brings the surface its text was chosen for.
    let pad = 20.0;
    let (label_w, chart_w, bar_h, pitch, top) = (pad + 132.0, 430.0, 8.0, 30.0, pad + 74.0);
    let bottom = top + rows.len() as f64 * pitch - (pitch - bar_h);
    let width = label_w + chart_w + 92.0 + pad;
    let height = bottom + 36.0;
    let x_of = |v: f64| label_w + v / max * chart_w;
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="{title}: time per scenario against {base}">"#,
        title = escape_html(field),
        base = escape_html(base)
    );
    // Chosen in OKLCH at the brand hue (258), shipped as sRGB so every renderer agrees.
    s.push_str(
        "<style>text{font:12px system-ui,-apple-system,'Segoe UI',sans-serif;fill:#1c222b}\
         .title{font-size:16px;font-weight:600;letter-spacing:-0.012em}.sub{font-size:11.5px;fill:#656c78}\
         .num,.axis{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}.axis{font-size:10.5px;fill:#656c78}\
         .rule,.ref{stroke:#d8dde4}.ref{stroke-dasharray:2 3}.track{fill:#eff3f8}.bar{fill:#979fab}\
         .base{fill:#2460b7}.base+text{fill:#2460b7;font-weight:600}\
         @media (prefers-color-scheme: dark){text{fill:#e4e8ef}.sub,.axis{fill:#9399a2}.rule,.ref{stroke:#32373e}.track{fill:#1c2127}.bar{fill:#4d5663}.base{fill:#70a6f5}.base+text{fill:#70a6f5}}</style>",
    );
    let _ = write!(
        s,
        r#"<text class="title" x="{pad}" y="{:.1}">{}</text><text class="sub" x="{pad}" y="{:.1}">Time per scenario against {}: geometric mean over the scenarios both passed (lower is faster)</text><line class="rule" x1="{pad}" y1="{:.1}" x2="{:.1}" y2="{:.1}"/>"#,
        pad + 19.0,
        escape_html(field),
        pad + 40.0,
        escape_html(base),
        pad + 56.0,
        width - pad,
        pad + 56.0
    );
    // The base's own time, as a reference line every bar is read against.
    let rx = x_of(1.0);
    let _ = write!(
        s,
        r#"<line class="ref" x1="{rx:.1}" y1="{:.1}" x2="{rx:.1}" y2="{bottom:.1}"/>"#,
        top - 6.0
    );
    for (i, (tool, v)) in rows.iter().enumerate() {
        let y = top + i as f64 * pitch;
        let cy = y + bar_h / 2.0 + 4.2;
        let _ = write!(
            s,
            r#"<text x="{:.1}" y="{cy:.1}" text-anchor="end">{}</text>"#,
            label_w - 12.0,
            escape_html(tool)
        );
        match v {
            Some(v) => {
                let class = if tool == base { "bar base" } else { "bar" };
                let w = (x_of(*v) - label_w).max(2.0);
                // Close to the base, the second decimal is the difference.
                let shown = if *v < 2.0 {
                    format!("{v:.2}")
                } else {
                    format!("{v:.1}")
                };
                let _ = write!(
                    s,
                    r#"<rect class="track" x="{label_w}" y="{y:.1}" width="{chart_w}" height="{bar_h}" rx="4"/><rect class="{class}" x="{label_w}" y="{y:.1}" width="{w:.1}" height="{bar_h}" rx="4"><title>{t}: {v:.2}× {b}'s time</title></rect><text class="num" x="{:.1}" y="{cy:.1}">{shown}×</text>"#,
                    label_w + w + 8.0,
                    t = escape_html(tool),
                    b = escape_html(base)
                );
            }
            None => {
                let _ = write!(
                    s,
                    r#"<text class="sub" x="{label_w}" y="{cy:.1}">no scenario passed in common</text>"#
                );
            }
        }
    }
    let _ = write!(
        s,
        r#"<text class="axis" x="{rx:.1}" y="{:.1}" text-anchor="middle">1× = {}</text>"#,
        bottom + 18.0,
        escape_html(base)
    );
    s.push_str("</svg>");
    s
}

/// A metric's label without its field: "login_form (iOS (macOS runner))" is "login_form".
pub fn label_in(label: &str, field: &str) -> String {
    label
        .strip_suffix(&format!(" ({field})"))
        .unwrap_or(label)
        .to_string()
}

/// A scenario's row name: an app flow with its suite ("tam/gestures", not the bench app's
/// "app/gestures"), anything else by its label.
pub fn row_name(m: &MetricResult, field: &str) -> String {
    let label = label_in(&m.label, field);
    let key = m.key.rsplit(':').next().unwrap_or(&m.key);
    match key.split_once('-') {
        Some((suite @ ("app" | "tam"), _)) => format!("{suite}/{label}"),
        _ => label,
    }
}

/// A field's every scenario at a glance, for the README: a row per scenario, a column per
/// tool, each cell the tool's time (its median over passing runs), shaded by how far it is from
/// the row's fastest, which stands out; ✗ for a tool that passed too few runs to be timed.
pub fn scenario_scores_svg(field: &str, metrics: &[MetricResult], tools: &[String]) -> String {
    use std::fmt::Write;
    let rows: Vec<&MetricResult> = metrics.iter().filter(|m| is_scenario_time(m)).collect();
    let pad = 20.0;
    let (label_w, col_w, row_h, top) = (pad + 190.0, 92.0, 24.0, pad + 96.0);
    let width = label_w + col_w * tools.len() as f64 + pad;
    let height = top + rows.len() as f64 * row_h + 26.0;
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="{title}: every scenario's time per tool">"#,
        title = escape_html(field)
    );
    // Chosen in OKLCH at the brand hue (258), shipped as sRGB so every renderer agrees. The
    // ramp fades toward the page: ink weight marks how far a time is from the row's fastest.
    s.push_str(
        "<style>text{font:12.5px system-ui,-apple-system,'Segoe UI',sans-serif;fill:#1c222b}\
         .title{font-size:16px;font-weight:600;letter-spacing:-0.012em}.sub{font-size:11.5px;fill:#656c78}\
         .head{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:10px;letter-spacing:0.1em;fill:#656c78}\
         .num,.fail{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:11.5px}\
         .rule{stroke:#d8dde4}.best{fill:#2460b7}.best+text{fill:#fafcff;font-weight:600}\
         .near{fill:#bfd9ff}.mid{fill:#ddebfe}.far{fill:#eff5fe}.fail{fill:#6c727b}\
         @media (prefers-color-scheme: dark){text{fill:#e4e8ef}.sub,.head{fill:#9399a2}.rule{stroke:#32373e}.best{fill:#70a6f5}.best+text{fill:#0c121a}.near{fill:#213654}.mid{fill:#202b3a}.far{fill:#1d2229}.fail{fill:#7c8188}}</style>",
    );
    let _ = write!(
        s,
        r#"<text class="title" x="{pad}" y="{:.1}">{}: every scenario</text><text class="sub" x="{pad}" y="{:.1}">Median seconds over passing runs, lower is faster.</text><text class="sub" x="{pad}" y="{:.1}">The solid blue is each row's fastest; ✗ means too few runs passed.</text>"#,
        pad + 19.0,
        escape_html(field),
        pad + 40.0,
        pad + 56.0
    );
    let _ = write!(
        s,
        r#"<text class="head" x="{:.1}" y="{:.1}" text-anchor="end">scenario</text>"#,
        label_w - 14.0,
        pad + 80.0
    );
    for (j, t) in tools.iter().enumerate() {
        let x = label_w + col_w * j as f64 + col_w / 2.0;
        let _ = write!(
            s,
            r#"<text class="head" x="{x:.1}" y="{:.1}" text-anchor="middle">{}</text>"#,
            pad + 80.0,
            escape_html(t)
        );
    }
    let _ = write!(
        s,
        r#"<line class="rule" x1="{pad}" y1="{:.1}" x2="{:.1}" y2="{:.1}"/>"#,
        pad + 88.0,
        width - pad,
        pad + 88.0
    );
    for (i, m) in rows.iter().enumerate() {
        let y = top + i as f64 * row_h;
        let _ = write!(
            s,
            r#"<text x="{:.1}" y="{:.1}" text-anchor="end">{}</text>"#,
            label_w - 14.0,
            y + 16.0,
            escape_html(&row_name(m, field))
        );
        let best = tools
            .iter()
            .filter_map(|t| m.values.get(t).copied().flatten())
            .filter(|v| v.is_finite())
            .fold(f64::INFINITY, f64::min);
        for (j, t) in tools.iter().enumerate() {
            let x = label_w + col_w * j as f64;
            let value = m.values.get(t).copied().flatten().filter(|v| v.is_finite());
            let tone = value.map(|v| {
                let r = v / best;
                if r <= 1.0 + 1e-9 {
                    "cell best"
                } else if r <= 1.25 {
                    "cell near"
                } else if r <= 2.0 {
                    "cell mid"
                } else {
                    "cell far"
                }
            });
            if let Some(tone) = tone {
                let _ = write!(
                    s,
                    r#"<rect class="{tone}" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="2"/>"#,
                    x + 1.0,
                    y + 2.0,
                    col_w - 2.0,
                    row_h - 4.0
                );
            }
            match value {
                Some(v) => {
                    let _ = write!(
                        s,
                        r#"<text class="num" x="{:.1}" y="{:.1}" text-anchor="end">{v:.1} s</text>"#,
                        x + col_w - 10.0,
                        y + 16.0
                    );
                }
                None => {
                    let _ = write!(
                        s,
                        r#"<text class="fail" x="{:.1}" y="{:.1}" text-anchor="end">✗</text>"#,
                        x + col_w - 10.0,
                        y + 16.0
                    );
                }
            }
        }
    }
    s.push_str("</svg>");
    s
}

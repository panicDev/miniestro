# The web benchmark in Firefox

The same flows, app and fields as Chrome's (`bench/web-flows`, desktop 1280 × 800 and "as a
Pixel 7"), on the same GitHub runners (Linux, Windows, macOS), in Firefox. `web-bench.yml` with
`browser: firefox` runs them; `browser: chrome` (the default) is Chrome's benchmark, unchanged.

## The Firefox

**Firefox 162.0**, the latest release (`FIREFOX_VERSION` in `web-bench.yml`; Mozilla's
`LATEST_FIREFOX_VERSION` when it was pinned). Every runner installs it the same way:
`browser-actions/setup-firefox@v1` with that version, from Mozilla's release archive, its path
handed to miniestro as `MINIESTRO_FIREFOX` (as Chrome's is `MINIESTRO_CHROME`).

## The field

| Tool | In Firefox? | How | As a Pixel 7 |
|---|---|---|---|
| miniestro | yes (#68, #78) | `--device firefox`: Firefox over WebDriver BiDi, `MINIESTRO_FIREFOX` | its own `--emulate pixel-7` (`MINIESTRO_EMULATE`): screen, scale, user agent, and touch through Firefox's profile prefs (Firefox 162 has no BiDi touch override) |
| Maestro | **no**: sits the Firefox fields out | its web mode is chromedriver and CDP only (`CdpWebDriver`, `ChromeDriverService` in maestro-client 2.11.0) | |

The README notes Maestro's absence under each Firefox field (`MINIESTRO_BENCH_NOT_MEASURED`).

**Firefox as a Pixel 7.** Firefox has no device emulation of Chrome's kind (one switch for screen,
scale, touch, mobile viewport and user agent). miniestro gets the 412 × 839 page, the scale (2.625) and
a Pixel 7 user agent — Firefox for Android's (`firefox_user_agent` in `web.rs`); the benchmark app
reads neither, so the field's pages are the same. Stock Firefox 162 has no BiDi touch override, so
miniestro runs the phone fields with a mouse's pointer: a page that asks `ontouchstart` or
`(pointer: coarse)` sees a desktop.

## Running it

    gh workflow run web-bench.yml -f browser=firefox
    gh workflow run web-bench.yml -f browser=firefox -f fields=pixel-7 -f systems=linux

Each job's results are `web-results-firefox-<field>-<system>-<n>`, each report
`web-report-firefox-<field>-<system>` (Chrome's keep their names). For the README:

    miniestro-bench readme --section firefox \
      --field firefox:desktop:linux=web-firefox-desktop-linux.json \
      --field firefox:desktop:windows=web-firefox-desktop-windows.json \
      --field firefox:desktop:macos=web-firefox-desktop-macos.json
    miniestro-bench readme --section firefox-phone --field firefox:pixel-7:linux=...

A `--field` given as `<browser>:<screen>:<runner>` is named as the README names the web fields
("Firefox (Linux runner)", "Firefox as a Pixel 7 (Linux runner)"); a new section goes in after
the README's last one.

## Locally

`MINIESTRO_BENCH_WEB_BROWSER=firefox` with `MINIESTRO_FIREFOX` runs miniestro in Firefox;
`node --test bench/web/browser.test.mjs` checks the field's browser choice without a browser.

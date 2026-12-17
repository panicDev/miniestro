---
name: miniestro
description: Write, run and debug Maestro-compatible UI flows on Android, iOS simulators and web pages (Chrome) with the miniestro CLI. Use when asked to test an app or a web page end to end, write a Maestro flow, or find out why a flow fails.
---

# miniestro

miniestro runs Maestro flows (YAML) on an Android device or emulator, an iOS simulator
(`--platform ios`) or a web page in Chrome (`--platform web`), fast. It reads the same flow files
as `maestro test`. A web flow names its page with `url: https://...` instead of `appId:`.

## Run

```sh
miniestro devices                     # what is connected
miniestro test flows/                 # every flow in a folder (config.yaml is honoured)
miniestro test login.yaml -e USER=me  # variables, visible as ${USER}
miniestro test flows/ --format junit --output report.xml
miniestro test flows/ --video         # a video of every flow in the debug output folder
miniestro test --failed               # only the flows that failed last time
miniestro lint flows/                 # check flows without a device
miniestro --platform web test web/    # web flows in a headless Chrome (--headed to watch)
```

Exit status: 0 all passed, 1 a flow failed, 2 the run could not start.

## Look at the device

```sh
miniestro hierarchy     # what is on screen: class, bounds, "text", #id, clickable
miniestro screenshot    # screenshot.png
```

Use the labels and ids `miniestro hierarchy` prints in selectors. `miniestro mcp` serves the same
over the Model Context Protocol (tools: look, run, save, screenshot).

## Write a flow

```yaml
appId: com.example.app
---
- launchApp:
    clearState: true
- tapOn: Sign in                 # text: a case-insensitive regex over the whole label
- tapOn:
    id: email                    # resource id, or the part after the /
- inputText: ${USER}
- assertVisible: Welcome
- scrollUntilVisible:
    element: Settings
- runFlow:
    when:
      visible: Allow
    commands:
      - tapOn: Allow
```

A selector takes `text` (a whole-label regex), `id`, `role` (the control's kind: a web tag, an
Android or iOS class), `placeholder` (what a field says before it is filled) and `testId`
(`data-testid` on the web, the resource id on Android), plus `index`, the state keys and the
relative ones; an element has to hold every key given.

Also: `back`, `pressKey`, `swipe`, `eraseText`, `hideKeyboard`, `extendedWaitUntil`,
`assertNotVisible`, `assertTrue`, `assertAccessible`, `copyTextFrom`, `pasteText`,
`setClipboard`, `takeScreenshot`, `runScript` / `evalScript` (JavaScript, with `http`, `faker` and `require`), `repeat`, `retry`,
`openLink`, `setLocation`, `setPermissions`, `setAirplaneMode`, `setDarkMode`, and
maestro-runner's `wait`, `runShell`, `dragAndDrop`, `openNotifications`, `acceptAlert`,
`dismissAlert`, and `runFlow` with `else`.

`assertAccessible` audits the screen the way a screen reader sees it: every control needs a text,
a description, a hint, or a child with one, and no two controls may share a name (an agent's
`tapOn` cannot tell those apart either). It checks every rule; name the ones to check with
`- assertAccessible: {rules: [duplicateLabel]}` (`unlabeledClickable`, `duplicateLabel`). The
failure lists each finding with its bounds, so a flow doubles as an accessibility test.

## Answer the page's requests

A web flow can answer its page's requests instead of the network, so a page under test needs no
backend:

```yaml
appId: http://localhost:3000
network:
  - url: "**/api/users*"        # glob: `*` stays in a path segment, `**` crosses it
    method: GET                 # any method when left out
    status: 200                 # 200 when left out
    body: '{"users": []}'
    headers:
      content-type: application/json
---
- launchApp
- assertVisible: Ada
```

The first mock a request matches answers it. A request no mock matches goes to the network as
usual. The `body` is served as `application/json` when it starts with `{` or `[`, and as text
otherwise, unless a `headers` entry names a content type. The glob must cover the query string
too (`**/api/users*`, not `**/api/users`). Chrome only for now: another browser fails the flow
when it is asked to mock the network.

## When a flow fails

The error names the command and the element. Run `miniestro hierarchy` on the screen it stopped
on, compare the labels, and fix the selector (or wait for the element with
`extendedWaitUntil`). Failure screenshots go to the debug output folder, and the reports carry
their paths; `miniestro test --failed` reruns just those flows.

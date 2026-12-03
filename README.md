# AI Usage Widget

A small window (always on top by default) and tray / menu bar figures that show **Claude Code** and
**Codex** usage side by side: how much of each limit is left, how many tokens
went through today, and for Claude what those tokens would cost at API rates.
Each provider gets its own column in the widget and its own figure in the tray
(`CC 41  CX 22`, prefixes configurable). You choose which providers appear where.

Runs on Windows and macOS. The app itself opens no network connections: token
and cost figures are read from files on your machine. Limit percentages (how
much of each limit is used) come from each provider's own CLI, which asks its
servers using the login you already have: `claude -p "/usage"` for Claude,
`codex app-server` for Codex. When the
Codex CLI cannot be used, the widget shows the limits Codex wrote into its
session files the last time you ran Codex, which may be out of date.

Tiếng Việt: [README.vi.md](README.vi.md).

## What it shows

One Claude Code column (Codex shows tokens where Claude shows money):

```
┌─────────────────────────────────────┐
│  5-hour session              41%    │
│  ███████░░░░░░░░░░    1h52m left    │
│  at this rate: 68% by reset         │
├─────────────────────────────────────┤
│  Week · all models     23%  ███░░░  │
│  Week · Fable          22%  ███░░░  │
├─────────────────────────────────────┤
│  Today                 $85.31       │
│  1.4× the 7-day average             │
│  ▁▂▅▃█▂▁▄▆▃▂▅█▃                     │
└─────────────────────────────────────┘
```

The "at this rate" line (the third in the example) is the one that matters most.
It does not say where you are; it says where you land at reset if you keep using
at the same average pace as since this limit window started (5 hours for the
session, 7 days for the week). If that pace runs the
limit out before the reset, it gives the time it runs out.

Cards can be switched on and off individually: session and weekly percentages,
the forecast, today's cost or tokens, a 14-day chart, the model mix, cache hit
rate, the most expensive project, and the session currently open.

### The cost figure

It is **what that traffic would cost if billed at API prices**, not money taken
from your account. On a subscription you spend limits, not dollars, so the two
differ; the widget labels the figure "at API rates". Codex has no price table
in the app, so every Codex figure is tokens.

## Install

Download the installer for your platform from
[Releases](https://github.com/hoha-dev/ai-usage-widget/releases):

| Platform | File |
|---|---|
| macOS, Apple silicon | `…_aarch64.dmg` |
| macOS, Intel | `…_x64.dmg` |
| Windows | `…_x64-setup.exe` |

The installers are **not code-signed**: no signing identity is configured in
`tauri.conf.json` or the release workflow. Expect the operating system to warn:

- **macOS:** after the first blocked launch, open System Settings → Privacy &
  Security and choose *Open Anyway*. Or clear the download flag once:
  `xattr -dr com.apple.quarantine "/Applications/AI Usage.app"`.
- **Windows:** SmartScreen → *More info* → *Run anyway*.

## Using it

- **Left-click** a tray / menu bar item: show the widget if it is hidden, hide
  it if it is showing.
- **Right-click** a tray / menu bar item: a menu with "Show widget", "Open
  settings", "Refresh now", "Quit". "Show widget" always shows the widget,
  whatever state it is in; it does not toggle like a left-click.
- Closing the widget hides it; the app keeps running in the tray.
- On macOS the app has no Dock icon and runs as a menu bar utility, so the menu
  bar is where you reopen the widget, open settings and quit. On Windows the
  taskbar button also shows the highest session percentage.

The interface is in Vietnamese by default; switch to English under
*Settings → Display → Language*.

Settings are stored in:

- macOS: `~/Library/Application Support/ai-usage-widget/settings.json`
- Windows: `%APPDATA%\ai-usage-widget\settings.json`

## Where the data comes from

| Source | Gives | Read every |
|---|---|---|
| `~/.claude/projects/**/*.jsonl` | Claude tokens, cost at API rates, split by project and model | 3 s |
| `claude -p "/usage"` | Claude session and weekly limit percentages | 3 min |
| `codex app-server` → `account/rateLimits/read` | Current Codex limits | 3 min |
| `~/.codex/sessions/**/rollout-*.jsonl` | Codex tokens and limit percentages, as of the last Codex run on this machine | 3 s |

Both limit commands go over the network, and it is the CLI that does so with
your login, not the app. Neither runs a model, so neither spends tokens:
`/usage` reports `total_cost_usd: 0` and `num_turns: 0` in its JSON, and the app
asks `codex app-server` only for `account/rateLimits/read`, without starting a
thread. A `/usage` run costs about 3 seconds of CLI startup, which is why the
limit commands run every 3 minutes (configurable) rather than every few seconds.

If the `/usage` report changes shape and no limit line can be read, the widget
shows the report verbatim under the error instead of a blank card.

Codex limits refresh through `codex app-server` at the configured usage interval
(default 3 minutes), independently of Claude. The newest CLI or session reading
wins. Failed polls preserve the last reading and back off up to 30 minutes.
Use Refresh now or the Codex error card’s Retry button to read again.
The configured Codex folder is passed to the CLI as `CODEX_HOME`.

The app does **not** read `~/.claude/.credentials.json` or `~/.codex/auth.json`,
and never sends your usage data anywhere. Reasoning in
[ADR 0003](docs/decisions/0003-khong-doc-credentials.md).

### When a source is not found

- **`claude` not found.** An app opened from Finder does not inherit the
  terminal's `PATH`, so the app searches for `claude` itself. If it still cannot
  find it, run `which claude` and paste the result into *Settings → Data sources
  → Claude Code → Path to the `claude` command*. The four search layers are in
  [ADR 0004](docs/decisions/0004-tim-lenh-claude.md).
- **No Codex data.** The app reads `$CODEX_HOME/sessions`, falling back to
  `~/.codex/sessions`. An app opened from Finder or at login does not see
  variables set in `.zshrc` or `.bashrc`, so if your Codex lives elsewhere, put
  its folder in *Settings → Data sources → Codex → Codex folder*. `~` is allowed.
- **Codex CLI not found.** On macOS the app looks for `codex` on `PATH`, then
  in `~/.local/bin`, `~/.bun/bin`, nvm's Node versions (newest first),
  `/opt/homebrew/bin` and `/usr/local/bin`. On Windows it looks for `codex.exe`
  or `codex.cmd` on `PATH`, then in `.local\bin` and `.bun\bin` under your user
  folder. There is no setting for its path yet. Without the CLI, Codex tokens
  still show, and limits fall back to the session files.

## Development

Needs a Rust toolchain:

```bash
winget install Rustlang.Rustup                                      # Windows
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh      # macOS
```

Windows 11 ships WebView2, and macOS uses the system WKWebView, so neither needs
a separate runtime. macOS needs the Xcode Command Line Tools for the linker:

```bash
xcode-select --install     # skip if already installed
```

Then:

```bash
npm install
npm run tauri dev
```

Packaging: `npm run tauri build`. On macOS it produces a `.dmg`, on Windows an
NSIS installer. Cross-compiling is not possible, and a target that does not
belong to the current platform is skipped **without an error**.

The app reads the same transcript files that hold your conversations. Tests use
the fixtures in `src-tauri/tests/fixtures/`; see [AGENTS.md](AGENTS.md) for which
fields the code may read from live data.

### Checks before committing

```bash
cargo fmt    --manifest-path src-tauri/Cargo.toml --check
cargo check  --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test   --manifest-path src-tauri/Cargo.toml
```

The release workflow runs the same gate before building, on every `v*` tag.

### Building behind a proxy that blocks GitHub

On Windows, `npm run tauri build` downloads NSIS to package the installer.
Behind a proxy that blocks `github.com` this fails with
`CONNECT proxy failed: 407`, even though `cargo` and `npm` work.

Fix: fetch the two files another way and put them where Tauri looks, and it
skips the download.

| File | From | SHA1 |
|---|---|---|
| `nsis-3.11.zip` | `github.com/tauri-apps/binary-releases/releases/download/nsis-3.11/` | `EF7FF767E5CBD9EDD22ADD3A32C9B8F4500BB10D` |
| `nsis_tauri_utils.dll` | `github.com/tauri-apps/nsis-tauri-utils/releases/download/nsis_tauri_utils-v0.5.3/` | `75197FEE3C6A814FE035788D1C34EAD39349B860` |

```bash
D="$LOCALAPPDATA/tauri/NSIS"
mkdir -p "$D" && unzip -q nsis-3.11.zip -d /tmp/nx && cp -r /tmp/nx/nsis-3.11/. "$D/"
mkdir -p "$D/Plugins/x86-unicode" && cp nsis_tauri_utils.dll "$D/Plugins/x86-unicode/"
```

Tauri checks exactly these 13 paths; **if one is missing it deletes the whole
folder and downloads again**, so all of them must be in place before building:

```
makensis.exe                    Include/MUI2.nsh
Bin/makensis.exe                Include/FileFunc.nsh
Stubs/lzma-x86-unicode          Include/x64.nsh
Stubs/lzma_solid-x86-unicode    Include/nsDialogs.nsh
Plugins/x86-unicode/            Include/WinMessages.nsh
  nsis_tauri_utils.dll          Include/Win/COM.nsh
                                Include/Win/Propkey.nsh
                                Include/Win/RestartManager.nsh
```

Versions must match: the current Tauri CLI requires NSIS 3.11 and plugin
v0.5.3, and rejects others by SHA1.

## Documentation

The design documents are written in Vietnamese.

| File | Contents |
|---|---|
| [docs/backlog.md](docs/backlog.md) | work queue, 44 items, each with acceptance criteria |
| [docs/data-sources.md](docs/data-sources.md) | the three data sources, with real measurements |
| [docs/architecture.md](docs/architecture.md) | architecture and data flow |
| [docs/ui-spec.md](docs/ui-spec.md) | layout and every setting |
| [docs/decisions/](docs/decisions/) | why Tauri, which data sources, why credentials are never touched, finding `claude`, multiple providers |
| [AGENTS.md](AGENTS.md) | rules for AI agents working in this repository |

## Performance and size

Measured before Codex support was added; the current build has not been
re-measured.

| | Windows 11 | macOS 15 ARM |
|---|---|---|
| Installer | 2.0 MB (NSIS) | 2.7 MB (`.dmg`) |
| Binary size | 8.8 MB | 6.2 MB (Mach-O arm64) |
| Clean build | — | 2 min 7 s |
| Idle RAM | 181 MB private (app 8.5 MB + 6 WebView2 processes) | not measured |
| Scan of 98 MB of transcripts | 207 ms | not measured |
| One `claude -p /usage` run | ~2.9 s, 0 tokens | ~2.9 s, 0 tokens |

The RAM figure is far above the original estimate and weakens the case for
Tauri; see the addendum at the end of
[ADR 0001](docs/decisions/0001-tauri-thay-vi-electron.md).

## Project progress

40 of 45 backlog items are done. Multi-provider support is in: the Codex source,
a multi-column widget, and one tray item per provider.

Waiting for a check on real hardware:

- **CUW-052** text-only menu bar items on macOS.
- **CUW-082** the macOS installer: no Dock icon, the hide-from-taskbar option
  absent on macOS, settings under `~/Library/Application Support/ai-usage-widget/`.
- **CUW-094** one tray item per provider on macOS and Windows.

Measured but not fixed yet: Claude price table coverage has not been re-measured
(**CUW-097**), and a full scan of Claude transcripts takes 3.7 s over 7997 files
(**CUW-098**).

Details in [docs/backlog.md](docs/backlog.md).

## License

[MIT](LICENSE)

<p align="center">
  <img alt="kMonitor" src="assets/icon.png" width="112">
</p>

<h1 align="center">kMonitor</h1>

<p align="center">
  <b>A light, good-looking system monitor for Windows: CPU, GPU, memory and the apps behind them.</b><br>
  Processes are grouped by what they belong to, so all of Unreal Engine shows up as one line with its total.<br>
  Lives in the tray, has a mini monitor one click away, and tracks what your PC costs in electricity.
</p>

<p align="center">
  <img alt="Windows 10 · 11" src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0a84ff?style=flat-square&logo=windows&logoColor=white">
  <img alt="Tauri 2 · Rust" src="https://img.shields.io/badge/built%20with-Tauri%202%20%C2%B7%20Rust-24c8db?style=flat-square&logo=tauri&logoColor=white">
  <img alt="Stream Deck plugin" src="https://img.shields.io/badge/Stream%20Deck-plugin-bf5af2?style=flat-square">
  <img alt="Português · English · Español" src="https://img.shields.io/badge/languages-pt%20%C2%B7%20en%20%C2%B7%20es-30d158?style=flat-square">
  <a href="https://github.com/Kromaverso/k-monitor/releases/latest"><img alt="Download" src="https://img.shields.io/github/v/release/Kromaverso/k-monitor?style=flat-square&label=download&color=0a84ff"></a>
</p>

<p align="center">
  <a href="#features"><b>Features</b></a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#get-started">Get started</a> ·
  <a href="#cpu-data-and-safety">CPU support</a> ·
  <a href="#energy-cost">Energy cost</a> ·
  <a href="#stream-deck">Stream Deck</a> ·
  <a href="README.pt-BR.md">Português</a>
</p>

<p align="center">
  <img alt="kMonitor overview: CPU, GPU and memory rings, history and logical cores" src="docs/images/overview.png" width="860">
  <br>
  <sub>Overview: load, temperatures, clocks and power at a glance, with a two-minute history.</sub>
</p>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>🧩 Grouped by app</h3>
      Unreal Editor, its shader compilers and its helpers count as one Unreal Engine line. Same for browsers, games, dev tools and more, and you choose the rules.
    </td>
    <td width="25%" valign="top">
      <h3>🪶 Light</h3>
      A Rust core and a native WebView, about 4 MB installed. With every window closed it reads only the totals, every 2 seconds.
    </td>
    <td width="25%" valign="top">
      <h3>🖥️ Intel and AMD x64</h3>
      CPU usage, frequency, memory and processes use standard Windows APIs; GPU sensors are available when supported by the vendor driver.
    </td>
    <td width="25%" valign="top">
      <h3>⚡ What it costs</h3>
      Logs your PC's energy hour by hour and turns it into money with your local tariff, split by category.
    </td>
  </tr>
</table>

### 🌍 3 languages

Português (Brasil), English and Español. kMonitor follows the Windows language, or the one you pick in Settings. The tray menu, the installer and the Stream Deck plugin follow along.

To add a language, add a dictionary to [`src/locales.ts`](src/locales.ts) keyed by the Portuguese text, and list it in [`src/i18n.ts`](src/i18n.ts).

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <img alt="Processes grouped by category with CPU, GPU, memory and VRAM" src="docs/images/processes.png">
      <br>
      <sub>Processes grouped by category, with totals per group.</sub>
      <h3>Heavy processes, grouped</h3>
      See processes by category, by app or as a flat list, sorted by CPU, GPU, memory or VRAM. Expand a category to see its apps, and an app to see each process.
      <br><br>
      Right-click to move an app to another category, open its file location or end it. Helpers like a launcher's WebView inherit the category of whoever started them.
    </td>
    <td width="50%" valign="top">
      <img alt="Mini monitor with CPU, GPU and RAM rings and the busiest categories" src="docs/images/mini.png" width="300">
      <br>
      <sub>The mini monitor, opened from the tray icon.</sub>
      <h3>Tray and mini monitor</h3>
      The tray icon shows CPU and GPU as live bars, or either one as a number. Click it for the mini monitor; double-click for the full app.
      <br><br>
      Pin the mini monitor and it becomes a floating widget you can drag anywhere. Closing the main window keeps kMonitor in the tray.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img alt="Energy page with power now, cost today and this month, daily and hourly charts and cost by category" src="docs/images/energy.png">
      <br>
      <sub>Energy: power at the wall, cost per day, hour and category.</sub>
      <h3>Energy and cost</h3>
      Power right now at the wall, today's and this month's cost, a month forecast, the last 30 days and today hour by hour. The cost is split between categories, so you see what Unreal or your games cost this month.
      <br><br>
      Export everything to spreadsheets (per day, per hour, per category) with one click.
    </td>
    <td width="50%" valign="top">
      <img alt="My PC page with processor, motherboard, graphics, memory sticks, storage and displays" src="docs/images/system.png">
      <br>
      <sub>My PC: the whole hardware inventory.</sub>
      <h3>My PC, and a card to share</h3>
      Processor, motherboard and BIOS, each graphics card, every memory stick, disks and free space, displays, network and Windows version.
      <br><br>
      <b>Share</b> copies the specs as text or as an image card, without the PC name, network or serial numbers.
    </td>
  </tr>
</table>

<p align="center">
  <img alt="Shareable specs card" src="docs/images/share-card.png" width="640">
  <br>
  <sub>The shareable specs card.</sub>
</p>

## How it works

```
 ┌───────────────────────────── kMonitor (Rust) ─────────────────────────────┐
 │  sampler thread, once per second (every 2 s in the tray)                  │
 │   ├─ sysinfo ............ CPU per core, memory, processes                 │
 │   ├─ PDH counters ....... GPU usage and VRAM per process (like Task Mgr)  │
 │   ├─ DXGI + NVML ........ graphics cards, temperature, power, clocks, fan │
 │   ├─ Windows APIs ....... CPU usage/frequency, memory and processes       │
 │   └─ categories ......... name / path rules, helpers inherit their parent │
 │                                                                           │
 │  energy.json ◀─ Wh per hour, per day and per category                     │
 │  tray icon   ◀─ live bars          windows ◀─ events ─▶ React UI          │
 │  127.0.0.1:47615 ─▶ Stream Deck plugin                                    │
 └───────────────────────────────────────────────────────────────────────────┘
```

Everything stays on your PC. The optional local API for the Stream Deck plugin is disabled by default; when enabled, it binds only to `127.0.0.1`.

## Get started

This repository does not yet publish a signed installer. The project is configured to build a per-user NSIS installer for Windows 11 x64 (Intel/AMD), without requesting elevation. After running the `Windows installer` workflow, download the `kMonitor-windows-x64-nsis` artifact from that GitHub Actions run. Compare the included `.sha256` sidecar with the installer to detect accidental corruption; a hash is not a code signature, so also verify the source and Actions run before opening it.

When upgrading from an older kMonitor build that used an elevated scheduled task, uninstall that old build in Windows Settings → Apps, then check Task Scheduler and remove the `kMonitor` task if it remains (this may require administrator approval). The new per-user installer intentionally does not silently modify an existing elevated task.

The Stream Deck plugin is in the same release: [**kMonitor.streamDeckPlugin**](https://github.com/Kromaverso/k-monitor/releases/latest/download/kMonitor.streamDeckPlugin).

**Build from source** on Windows 11 x64 with [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/) 20 or newer and the WebView2 runtime:

```bash
git clone https://github.com/domnilander/MonitorDeSistema.git
cd MonitorDeSistema
npm install
npm run tauri dev      # run the app
npm run tauri build    # build the installer into src-tauri/target/release/bundle/nsis
```

The installer is a user-level NSIS package; it does not bundle or install a kernel driver and does not register an elevated scheduled task. The mini monitor is the desktop widget: open it from the tray or in Settings, then pin and drag it.

## CPU data and safety

CPU usage, logical cores and frequency are available for Intel and AMD x64 through standard Windows APIs. This build intentionally does not install kernel drivers or request administrator rights, so measured CPU temperature and package power are not provided. Energy use of the CPU is an estimate based on load, not a sensor measurement. GPU sensor availability depends on the installed vendor driver.

## Energy cost

- **What's measured:** GPU sensors available through vendor drivers, as well as CPU load and frequency.
- **What's estimated:** CPU power from load, and the rest of the PC as a fixed wattage. This is not a replacement for a wall power meter.
- **By category:** CPU energy goes to categories by their share of CPU load, GPU energy by their share of GPU load. What no app uses (idle, motherboard, displays) is the **PC baseline**.
- **Tariff:** comes set for São Paulo (Enel SP, B1 residential, ANEEL REH 3.596/2026) with the monthly tariff flag and taxes, and every value is editable.
- **Storage:** `%APPDATA%\com.kromaverso.kmonitor\energy.json`, every hour kept (about 1 MB a year). **Export spreadsheet** writes three CSVs to `Documents\kMonitor`.

## Stream Deck

<p align="center">
  <img alt="Stream Deck keys: CPU and GPU load and temperature, RAM, VRAM, GPU power, a graph and dual rings" src="docs/images/streamdeck.png" width="620">
</p>

The plugin in [`streamdeck/`](streamdeck) shows live gauges on your keys: CPU or GPU load and temperature, both at once in two rings, RAM, VRAM, GPU power or the whole PC's power, as a gauge or a 40-second graph. Pressing a key opens kMonitor or the mini monitor. It reads kMonitor's local API, which is disabled by default and can be enabled in Settings.

```bash
cd streamdeck
npm install
npm run build          # creates release/kMonitor.streamDeckPlugin; double-click it to install
```

## Under the hood

| Endpoint (127.0.0.1:47615) | What it does |
|---|---|
| `GET /v1/stats` | CPU, GPU, memory, power and a short history, as JSON |
| `GET /v1/open` | Shows the main window |
| `GET /v1/mini` | Toggles the mini monitor |

```
src/                     React UI (main window and mini monitor)
├── pages/               Overview, Processes, Categories, Energy, My PC, Settings
├── i18n.ts, locales.ts  translations
├── share.ts             shareable specs text and image card
└── capture.ts           sample data for the README screenshots
src-tauri/src/
├── monitor.rs           the sampler
├── gpu.rs               PDH, DXGI and NVML
├── categories.rs        default categories and matching
├── energy.rs            energy log, split and CSV export
├── server.rs            local API for the Stream Deck
├── shell.rs, tray.rs    windows, tray menu and live tray icon
└── specs.rs             hardware inventory (WMI)
streamdeck/              Stream Deck plugin
tools/capture.mjs        renders the screenshots in docs/images
tools/share-card.mjs     renders the shareable card example
tools/render-icons.mjs   renders assets/icon.png and heart-icon.png from the SVGs
```

To refresh the screenshots, run `npx vite` and then `node tools/capture.mjs en` and `node tools/share-card.mjs en`. The pages run on sample data in the browser, not on your PC's.

## Privacy

- Nothing leaves your PC. There's no account, telemetry or update check.
- The local API answers only on `127.0.0.1` and only to local programs: it refuses any request from a web browser and any `Host` other than this PC, so websites can't read it or open kMonitor's windows. It can be turned off in Settings.
- The shareable card leaves out the PC name, network and serial numbers.

---

<p align="center">
  <sub>Made by <a href="https://github.com/Kromaverso">Kromaverso</a>. Stream Deck is a trademark of Elgato (Corsair); kMonitor is not affiliated with Elgato.</sub>
</p>

<p align="center">
  <img src="assets/icon.png" alt="Multi-Service Console" width="96" />
</p>

# Multi-Service Console

An IntelliJ-inspired desktop process launcher and live console log viewer for running multiple microservices, frontend dev servers, databases, and messaging infrastructure (Java / Spring Boot, Node.js, Kafka, Docker Compose, Python, or custom shell commands) from a single window.

Built with **Tauri v2**, **Rust**, **React**, **TypeScript**, and **Vite**.

---

## Why Multi-Service Console?

When working on multi-service applications, juggling half a dozen terminal tabs—remembering commands, working directories, ports, and hunting through scrolled-off stack traces—gets exhausting. Multi-Service Console keeps all your project commands organized on the left and gives you a fast, searchable, IntelliJ-style console on the right.

## Features

### Left Process Registry & Stack Management
- **Project Groups:** Organize services by project or stack with collapsible headers and **Start Group** / **Stop Group** controls.
- **Drag-and-Drop Reordering:** Drag service cards to keep frequently used processes at the top and less used ones at the bottom; group startup order follows your arrangement.
- **Clear Status Distinction:** Running, starting, and crashed services stand out with colored accent borders while stopped services stay subtly dimmed.
- **One-Click Run / Stop / Restart:** Prominent **Start** / **Stop** buttons right on each service card.
- **Right-Click Context Menu:** Right-click any process card to **Edit Process...** (including **Delete Process**), **Start / Stop / Restart**, **Pop Out Console**, **Show in Explorer** (**Reveal in Finder** on macOS), or **Open Terminal** in that service's working directory.
- **Multi-Line Commands:** Write multiple commands on separate lines in the **Command** box and they automatically chain with `&&` (e.g. `mvn compile` followed by `mvn spring-boot:run`), with line continuation (`^` on Windows, `\` on macOS/Linux) and `#` comment support.
- **Live PID & Port Tracking:** Displays shell and child PIDs (click to copy), live listening TCP ports, uptime, unread error badges, and a 1-click **Kill Port** button to clear stuck ports.
- **Reliable Process Tree Cleanup:** Stops the whole process tree so background `java` / `node` processes do not linger: on Windows via `taskkill /T /F` plus child/port PID cleanup, on macOS and Linux by signalling the service's process group (`SIGTERM`, then `SIGKILL`).

### IntelliJ-Style Console Viewer
- **Virtualized 60fps Viewport:** Handles up to 25,000 buffered log lines per service with ANSI color rendering, optional timestamps (hidden by default; toggle with **Time**), and soft line wrapping (**Wrap**).
- **Smart Auto-Scroll & Scroll Lock:** Follows the latest output automatically, pauses when you scroll up to inspect an error (with a floating **Jump to Bottom** button), or locks explicitly via **Auto-Scroll / Scroll Locked**.
- **Find & Grep Filter (`Ctrl+F` / `⌘F`):** Search with Match Case (`Aa`), Regular Expressions (`.*`), Prev/Next match navigation, match counter, and **Filter Only** (grep) mode.
- **Level Filtering & Error Helpers:** Filter by `All`, `Errors`, or `Warn+Err`, jump between error blocks (`Prev Err` / `Next Err`), or copy error stack traces in one click via **Copy Last Error** and **Copy Errors**.
- **Clean Selection & Right-Click Copy:** Line numbers and timestamps are excluded from text selection—select any log text and press `Ctrl+C` (`⌘C` on macOS) or right-click for **Copy**, **Copy Lines** (copies all full lines touched by your selection), **Copy Error Block**, **Find in Console**, or **Clear Console**.
- **Pop-Out Windows:** Detach any service console into a separate larger window for multi-monitor debugging.

### Global & Workspace Configuration
- **Global Profile:** Stores personal services in `services.json` in the app's data folder: `%APPDATA%\multi-service-console\` on Windows, `~/Library/Application Support/multi-service-console/` on macOS, `~/.config/multi-service-console/` on Linux.
- **Workspace Mode (`multi-service-console.json`):** Open any project folder to store services directly in `<workspace>\multi-service-console.json` with automatic relative `cwd` paths (Git-friendly for sharing with teammates), or pass a workspace path as a CLI argument on launch.
- **Workspace Scanner:** Scan a folder up to 3 levels deep to auto-discover `package.json` scripts, Maven (`pom.xml`), Gradle (`build.gradle`), `docker-compose.yml`, and Django (`manage.py`) services.
- **JSON Import / Export & Themes:** Export or import service lists as JSON and switch between **System**, **Light**, and **Dark** themes.

---

## Getting Started

### Prerequisites
- [Node.js](https://nodejs.org/) (v20+ recommended)
- [Rust](https://rustup.rs/) (`rustup` / `cargo` stable)
  - **Windows:** Microsoft Visual Studio C++ Build Tools (Desktop development with C++) & WebView2 Runtime
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`)

### Run From Source

```bash
git clone https://github.com/venkatsalem/multi-service-console.git
cd multi-service-console
npm install
npm run tauri dev
```

For frontend-only Vite hot-reload:

```bash
npm run dev
```

### Build Production Bundle

```bash
npm run tauri build
```

Builds the native release executable and platform installer/app bundle under `src-tauri/target/release/`.

### Desktop Shortcuts & Clean Build (Windows & macOS)

Create desktop and app-menu shortcuts (automatically runs a Tauri release build if not built yet):

```bash
npm run shortcut                   # Desktop + Start Menu (Windows) or /Applications + Desktop alias (macOS)
npm run shortcut -- --build        # Force rebuild before creating/updating shortcuts
npm run shortcut -- --desktop      # Desktop shortcut/alias only
npm run shortcut -- --startmenu    # Start Menu shortcut only (Windows)
npm run shortcut -- --applications # Install into /Applications only (macOS)
```

Clean build artifacts:

```bash
npm run clean                      # Remove dist and Rust build artifacts (src-tauri/target)
npm run clean -- --keep-rust       # Remove dist/ bundles while keeping Rust target cache
```

### macOS Notes

The `.app` bundle built locally under `src-tauri/target/release/bundle/macos/Multi-Service Console.app` is unsigned by default, so the first launch may require right-click → **Open**.

Services run through `/bin/sh` with the environment of your login shell (`PATH`, `JAVA_HOME`, nvm, SDKMAN, …), so commands work the same as in Terminal even when the app is launched from Finder or the Dock. In multi-line commands, end a line with `\` to continue it (Windows uses `^`).

---

## Workspace Config Format

Workspace configs live at `<workspace>/multi-service-console.json` and support relative `cwd` paths:

```json
{
  "version": 1,
  "services": [
    {
      "id": "order-service",
      "name": "Order Service",
      "group": "Backend",
      "type": "java",
      "command": "mvn compile\nmvn spring-boot:run",
      "cwd": "./order-service",
      "ports": [8081],
      "readyPattern": "Started .*Application in"
    },
    {
      "id": "web-ui",
      "name": "Web UI",
      "group": "Frontend",
      "type": "node",
      "command": "npm run dev",
      "cwd": "./web-ui",
      "ports": [5173]
    }
  ]
}
```

---

## Project Structure

```text
multi-service-console/
├── assets/                  # App icon (icon.png, icon.ico)
├── electron/
│   ├── main.ts              # Electron windows, IPC handlers, dialogs, pop-outs
│   ├── preload.ts           # Typed contextBridge API
│   ├── processManager.ts    # Child process lifecycle, process-tree kill, PID/port tracking, log buffer
│   ├── shellEnv.ts          # Loads the login-shell environment on macOS/Linux
│   ├── ansiParser.ts        # ANSI SGR parser & log/stack-trace classifier
│   └── workspaceScanner.ts  # Auto-discovery for Maven/Gradle/Node/Docker/Python
├── shared/
│   └── types.ts             # Shared TypeScript interfaces
├── src/
│   ├── App.tsx              # Main shell, top bar, workspace switcher, pop-out mode
│   ├── components/
│   │   ├── ProcessSidebar.tsx
│   │   ├── ConsolePane.tsx
│   │   ├── ServiceFormModal.tsx
│   │   └── ScanWorkspaceModal.tsx
│   └── styles.css           # Light/Dark themes & layout styles
└── scripts/
    ├── package.mjs          # @electron/packager build script
    └── create-shortcut.mjs  # Windows Desktop & Start Menu shortcut generator
                             # (package.mjs builds Windows, macOS and Linux apps)
```

---

## Contributing

Contributions, bug reports, and feature ideas are welcome!

1. Fork the repository and create a feature branch.
2. Run `npm run build` to verify TypeScript (`tsconfig.json` and `tsconfig.electron.json`) and Vite production builds pass cleanly.
3. Open a pull request with a clear description of your change.

## License

Licensed under the [MIT License](LICENSE).

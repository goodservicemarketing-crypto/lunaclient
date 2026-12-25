# LunaClient — Beyond the Frame Limit.

A **pure native Rust desktop application** (`eframe` / `egui` — zero `index.html`, zero HTML/CSS/JS, zero WebView, zero Electron) for Minecraft: Java Edition, paired with a Fabric 1.21.4 HUD mod and a PostgreSQL/WebSocket backend.

## Monorepo Layout

| Path | Description |
| --- | --- |
| `crates/luna-desktop/` | Standalone native desktop launcher binary (`lunaclient` / `lunaclient.exe`) built with `eframe` + `egui`. No HTML, JS, or WebView. |
| `crates/luna-core/` | Pure Rust core engine: persistent settings, profile CRUD/export/import, Mojang manifest, Fabric/Quilt/Forge/NeoForge resolvers, SHA-1/SHA-256 downloader, Java detector, Microsoft OAuth Device Code → XBL → XSTS → MC Services auth, `sysinfo` telemetry & `options.txt` performance presets, mod conflict detector, resource-pack ZIP inspector, and local dedicated server manager. |
| `mods/lunaclient-hud/` | Fabric 1.21.4 in-game HUD mod (FPS, CPS, keystrokes, coords, direction, ping, sprint, drag-and-drop HUD editor on `Right Shift`, custom dark translucent main menu). |
| `apps/backend/` | Optional PostgreSQL + Express + WebSocket backend for friends, chat, parties, server discovery, announcements, and server-verified cosmetics. |
| `assets/branding/` | SVG logos, PNG/ICO icons, banners, backgrounds, and installer artwork. |

## Build & Run the Native Desktop App

```bash
# Run core unit tests
cargo test -p luna-core

# Build optimized native desktop executable
cargo build --release -p luna-desktop

# Run on Linux/macOS
./target/release/lunaclient

# Run on Windows (produces target\release\lunaclient.exe)
.\target\release\lunaclient.exe
```

## Real Integrations

- **Mojang Version Manifest**: fetches real release versions from `piston-meta.mojang.com`.
- **Modrinth v2 API**: live search and direct `.jar` / `.zip` download & install into your active profile's `mods/` or `resourcepacks/` folder.
- **System Telemetry**: live CPU, RAM, and OS detection via `sysinfo`.
- **Java Detection**: scans `JAVA_HOME` and `PATH` for installed Java runtimes.
- **Local Servers (LunaServers)**: writes real `server.properties`, `eula.txt`, and server folders (`world/`, `plugins/`, `mods/`, `logs/`, `backups/`).
- **Zero Fake Data**: no fake friends, fake FPS, fake online counts, fake news, or fake coin balances.

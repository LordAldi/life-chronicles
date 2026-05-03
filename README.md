# Text-Based High-School Life Simulator

`v0.0.2` is the first desktop playable prototype for a data-driven, text-based high-school life simulator.

The project currently runs through a Rust CLI and a Tauri desktop Chronicle prototype. The core supports JSON-loaded world data, weekly action planning, NPC plans, round-based week resolution, events, reactions, grammar text, save/load, actor-based knowledge filtering, and Tauri-ready API view models.

## Requirements

- Rust toolchain with Cargo.
- Node.js and npm for the Tauri/Svelte shell.
- PowerShell examples below assume Windows.

## Quick Start

```powershell
cargo run -p sim_cli -- load --data game/Core
```

Inspect a person or location from the player's known perspective:

```powershell
cargo run -p sim_cli -- inspect --data game/Core --entity Actor_Aki --actor Actor_Player --known-only
cargo run -p sim_cli -- inspect --data game/Core --entity Zone_Courtyard --actor Actor_Player --known-only
```

Check available and locked actions:

```powershell
cargo run -p sim_cli -- actions --data game/Core --actor Actor_Player --target Actor_Kenji --known-only
```

Build and validate a weekly plan:

```powershell
cargo run -p sim_cli -- plan --data game/Core --actor Actor_Player `
  --pick core.rumor.look_for_rumors:Zone_Courtyard `
  --pick core.rumor.confront_kenji_argument:Actor_Kenji `
  --pick core.academics.study:Subject_Math `
  --pick core.social.hang_out:Actor_Aki `
  --pick core.self.rest:Actor_Player
```

Resolve the week with NPC plans:

```powershell
cargo run -p sim_cli -- resolve-week --data game/Core --actor Actor_Player `
  --pick core.rumor.look_for_rumors:Zone_Courtyard `
  --pick core.rumor.confront_kenji_argument:Actor_Kenji `
  --pick core.academics.study:Subject_Math `
  --pick core.social.hang_out:Actor_Aki `
  --pick core.self.rest:Actor_Player
```

Save a resolved week:

```powershell
cargo run -p sim_cli -- save-resolve --data game/Core --actor Actor_Player `
  --pick core.rumor.look_for_rumors:Zone_Courtyard `
  --pick core.rumor.confront_kenji_argument:Actor_Kenji `
  --pick core.academics.study:Subject_Math `
  --pick core.social.hang_out:Actor_Aki `
  --pick core.self.rest:Actor_Player `
  --out saves/week1.json
```

Load a save and inspect runtime state:

```powershell
cargo run -p sim_cli -- load-save --data game/Core --save saves/week1.json --inspect Actor_Kenji --actor Actor_Player
```

## Useful JSON API Smokes

These commands exercise the UI-facing facade intended for the future Tauri layer:

```powershell
cargo run -p sim_cli -- load --data game/Core --json
cargo run -p sim_cli -- knowledge --data game/Core --actor Actor_Player --json
cargo run -p sim_cli -- actions --data game/Core --actor Actor_Player --target Actor_Kenji --known-only --json
cargo run -p sim_cli -- resolve-week --data game/Core --actor Actor_Player --pick core.rumor.look_for_rumors:Zone_Courtyard --json
```

## Desktop App

The desktop app is a Tauri v2 + Svelte + TypeScript Life Chronicle browser in `apps/chronicle`.

```powershell
cd apps/chronicle
npm.cmd install
npm.cmd run build
npm.cmd run smoke:screenshots
npm.cmd run tauri -- --help
npm.cmd run tauri dev
```

From WSL/Linux, use plain `npm` instead:

```bash
cd apps/chronicle
npm install
npm run build
npm run smoke:screenshots
npm run tauri -- --help
npm run tauri dev
```

The app loads `game/Core` through Tauri commands over the `sim_core` API facade. It can browse Now, Self, People, Places, and Story; build a validated weekly draft; resolve the week into a Chronicle recap; and save/load runtime state as JSON.

## Verification

```powershell
cargo fmt --all -- --check
cargo test
cd apps/chronicle
npm.cmd run build
npm.cmd run smoke:screenshots
npm.cmd run tauri -- build --debug --no-bundle
```

The screenshot smoke command runs the frontend in deterministic browser-only smoke mode and writes ignored artifacts under `apps/chronicle/smoke-artifacts/screenshots`.

## Release Notes

See `docs/releases.md`.

## Next Roadmap

The `v0.0.2` work focuses on the first desktop-facing Life Chronicle UI prototype.

See:

- `docs/v0.0.2_roadmap.md`
- `docs/ui_architecture.md`
- `docs/design_system.md`

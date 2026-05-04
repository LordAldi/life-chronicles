# Text-Based High-School Life Simulator

`v0.0.3` is the first generated-world desktop prototype for a data-driven, text-based high-school life simulator.

The project currently runs through a Rust CLI and a Tauri desktop Chronicle prototype. The core supports JSON-loaded world data, deterministic generated worlds, weekly action planning, bounded active NPC plans, simulation detail tier reports, round-based week resolution, events, reactions, passive rumor spread, grammar text, save/load, actor-based knowledge filtering, and Tauri-ready API view models.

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
cargo run -p sim_cli -- rumor-rules --data game/Core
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

The app loads `game/Core` through Tauri commands over the `sim_core` API facade. It can browse Now, Self, People, Places, and Story; build a validated weekly draft; resolve the week into a Chronicle recap with rumor spread and background-change entries; save/load runtime state as JSON; and create a generated runtime world from the `New Chronicle` flow.

Generated worlds are saved as runtime JSON files, not authored core data. In the app, open `New Chronicle`, choose `Northbridge Generated Small`, keep or edit the seed, and generate. The same profile and seed recreate the same generated world.

CLI generation and detail-tier diagnostics:

```powershell
cargo run -p sim_cli -- generate-world --data game/Core --profile core.world_profile.northbridge_generated_small --seed northbridge-001 --out saves/generated_northbridge.json
cargo run -p sim_cli -- sim-detail --data game/Core --save saves/generated_northbridge.json --actor Actor_Player
cargo run -p sim_cli -- aggregate-rules --data game/Core
cargo run -p sim_cli -- resolve-week --data game/Core --save saves/generated_northbridge.json --actor Actor_Player --pick core.rumor.look_for_rumors:Zone_Courtyard
cargo run -p sim_cli -- benchmark-npc-planning --data game/Core --profile core.world_profile.northbridge_generated_small --seed northbridge-001 --repeat 5 --json
cargo run -p sim_cli -- benchmark-npc-planning --data game/Core --profile core.world_profile.northbridge_benchmark_1k --seed northbridge-001 --repeat 3 --json
cargo run -p sim_cli -- bench-resolve-week --data game/Core --save saves/generated_northbridge.json --actor Actor_Player --pick core.rumor.look_for_rumors:Zone_Courtyard --iterations 5 --json
cargo run -p sim_cli -- bench-population-scale --data game/Core --people 10000 --iterations 5 --json
```

## Verification

Full v0.0.3 release verification:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\verify-v0.0.3.ps1
```

Individual checks:

```powershell
cargo fmt --all -- --check
cargo test
cd apps/chronicle
npm.cmd run build
npm.cmd run smoke:screenshots
npm.cmd run tauri -- build --debug --no-bundle
```

The release script writes ignored benchmark JSON under `target/v0.0.3-smoke/` and generated runtime saves under `saves/*.json`. The screenshot smoke command runs the frontend in deterministic browser-only smoke mode and writes ignored artifacts under `apps/chronicle/smoke-artifacts/screenshots`.

v0.0.3 tag checklist:

- Run `powershell -ExecutionPolicy Bypass -File scripts\verify-v0.0.3.ps1`.
- Run `git diff --check`.
- Manually open the desktop app with `cd apps/chronicle && npm.cmd run tauri dev`.
- Generate `Northbridge Generated Small` with seed `northbridge-001`.
- Inspect a generated student, generated place, and `PopulationGroup_CampusStudents`.
- Resolve a simple rumor plan, then confirm Story shows rumor spread, reactions, and Background Changes.
- Save and load the generated world.

## Release Notes

See `docs/releases.md`.

## Roadmaps

`v0.0.3` focuses on generated worlds, scalable simulation, and larger Life Chronicle play. `v0.0.4` is planned as a playability and navigation pass.

See:

- `docs/v0.0.4_roadmap.md`
- `docs/v0.0.3_roadmap.md`
- `docs/v0.0.3_benchmark_baseline.md`
- `docs/v0.0.2_roadmap.md`
- `docs/ui_architecture.md`
- `docs/design_system.md`

# Text-Based High-School Life Simulator

`v0.0.1` is the first source baseline for a data-driven, text-based high-school life simulator.

The project currently runs through a Rust CLI. A Tauri UI is planned next, but the core already supports JSON-loaded world data, weekly action planning, NPC plans, round-based week resolution, events, reactions, grammar text, save/load, actor-based knowledge filtering, and Tauri-ready API view models.

## Requirements

- Rust toolchain with Cargo.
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

## Verification

```powershell
cargo fmt --all -- --check
cargo test
```

## Release Notes

See `docs/releases.md`.

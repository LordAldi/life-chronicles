# Milestone Roadmap

This file is the short milestone index. Detailed milestone notes now live in version-specific files so this page stays readable.

## Current Status

Completed through Milestone 30.

The project is currently at `v0.0.3`: the first generated-world desktop prototype. It supports JSON-loaded data, deterministic world generation, weekly planning, active-detail NPC resolution, passive rumor spread, aggregate background updates, grammar text, save/load, known-only inspection, and the Tauri/Svelte Life Chronicle app.

## Version Milestones

| Version | Milestones | Status | Focus | Detail |
| --- | ---: | --- | --- | --- |
| `v0.0.1` | 1-17 | source baseline | Rust core, CLI, data registries, planning, resolution, reactions, save/load, knowledge filtering, API facade | [v0.0.1 milestones](milestones/v0.0.1.md) |
| `v0.0.2` | 18-23 | ready to tag | Life Chronicle UI architecture, Tauri shell, browser, planner, resolve/save/load UI, UI quality pass | [v0.0.2 milestones](milestones/v0.0.2.md) |
| `v0.0.3` | 24-30 | ready to tag | deterministic generated worlds, candidate providers, active detail tiers, passive rumors, aggregate background, release verification | [v0.0.3 milestones](milestones/v0.0.3.md) |
| `v0.0.4` | 31-36 | planned | entity pages, linked navigation, contextual planning, friendly action reasons, story affordances, loading/performance polish | [v0.0.4 milestones](milestones/v0.0.4.md) |

## Related Release Docs

- [Releases](releases.md)
- [v0.0.2 roadmap](v0.0.2_roadmap.md)
- [v0.0.3 roadmap](v0.0.3_roadmap.md)
- [v0.0.4 roadmap](v0.0.4_roadmap.md)
- [v0.0.3 benchmark baseline](v0.0.3_benchmark_baseline.md)
- [Life Chronicle redesign](redesign/README.md)
- [UI architecture](ui_architecture.md)
- [Design system](design_system.md)
- [Engine architecture](architecture.md)

## Useful Smoke Commands

```powershell
cargo run -p sim_cli -- load --data game/Core
cargo run -p sim_cli -- inspect --data game/Core --entity Actor_Aki --actor Actor_Player --known-only
cargo run -p sim_cli -- plan --data game/Core --actor Actor_Player --pick core.rumor.look_for_rumors:Zone_Courtyard
cargo run -p sim_cli -- resolve-week --data game/Core --actor Actor_Player --pick core.rumor.look_for_rumors:Zone_Courtyard
cargo run -p sim_cli -- generate-world --data game/Core --profile core.world_profile.northbridge_generated_small --seed northbridge-001 --report
powershell -ExecutionPolicy Bypass -File scripts\verify-v0.0.3.ps1
```

Desktop app:

```powershell
cd apps/chronicle
npm.cmd run build
npm.cmd run smoke:screenshots
npm.cmd run tauri dev
```

## Milestone Design Rules

Each milestone should:

- Keep JSON as the canonical data format.
- Keep the core engine generic and data-driven.
- Avoid domain-specific hardcoding in Rust.
- Add tests before relying on behavior.
- Preserve existing smoke commands where possible.
- Leave the repo runnable with `cargo test`.
- Prefer small CLI inspection commands before adding UI.

## First Playable Target

The first playable school loop is considered reached when:

- The player can inspect at least one student and one location.
- The player can build a 5-action weekly plan.
- At least several NPCs generate their own plans.
- A week resolves in rounds.
- Events are produced.
- At least one relationship changes.
- At least one academic stat changes.
- At least one rumor can spread or be investigated.
- The weekly summary uses grammar templates with variants.
- The result can be saved and loaded.

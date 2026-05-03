# Releases

## v0.0.2

Status: ready to tag.

Target: first desktop-facing Life Chronicle playable prototype.

Included:

- Life Chronicle UI architecture and design system. Completed in Milestone 18.
- Tauri shell and command bridge over the `sim_core` API facade. Completed in Milestone 19.
- Read-only Chronicle browser for Now, Self, People, Places, Plan, and Story. Completed in Milestone 20.
- Weekly planner UI for action-target picks and validation. Completed in Milestone 21.
- Week resolution recap plus save/load UI. Completed in Milestone 22.
- UI quality pass, responsive desktop polish, accessibility basics, and screenshot smoke verification. Completed in Milestone 23.

Release checklist:

- `cargo fmt --all -- --check`
- `cargo test`
- `cd apps/chronicle && npm.cmd run build`
- `cd apps/chronicle && npm.cmd run smoke:screenshots`
- `cd apps/chronicle && npm.cmd run tauri -- --help`
- `cd apps/chronicle && npm.cmd run tauri -- build --debug --no-bundle`

See `docs/v0.0.2_roadmap.md`.

## v0.0.1

Status: source release baseline.

This release wraps Milestones 1-17 into the first coherent playable foundation for the text-based high-school life simulator.

Included:

- Rust workspace with `sim_core` and `sim_cli`.
- JSON-loaded data registries for configs, components, effects, events, requirements, templates, reactions, and knowledge topics.
- High-school content slice with students, staff, locations, clubs, subjects, relationships, and rumor data.
- Weekly action planning with affordance menus, requirements, action costs, and hierarchy-based travel costs.
- Single-actor and full-week round-based resolution with NPC plans, events, reactions, grammar text, and save/load.
- Actor-based knowledge filtering for inspection, action menus, and rumor actions.
- Tauri-ready serializable API facade views for future UI commands.

Not included yet:

- Tauri app shell or frontend UI.
- Wasm scripting.
- Passive rumor spread, heat decay, or knowledge transfer from events.
- Save migrations or packaged builds.

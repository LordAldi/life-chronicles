# Releases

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

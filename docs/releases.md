# Releases

## v0.0.4

Status: planned.

Target: playability and navigation pass for generated Life Chronicle worlds.

Planned:

- Entity pages and link-based Chronicle navigation. Planned for Milestone 31.
- Contextual action planning from entity and story pages. Planned for Milestone 32.
- Player-facing locked-action reasons and hidden irrelevant actions. Planned for Milestone 33.
- Story and rumor affordances that answer “what can I do about this?” Planned for Milestone 34.
- Loading, responsiveness, and performance polish for long operations. Planned for Milestone 35.
- Generated world readability improvements. Planned for Milestone 36.

Roadmap:

- See `docs/v0.0.4_roadmap.md`.

## v0.0.3

Status: ready to tag.

Target: larger generated Life Chronicle worlds with scalable core planning.

Included:

- Deterministic runtime world generation from data-driven names, profiles, recipes, and authored anchors. Completed in Milestone 24.
- Data-driven NPC candidate providers and scalable planning benchmarks. Completed in Milestone 25.
- Desktop New Chronicle flow for generating, saving, loading, and browsing generated worlds. Completed in Milestone 26.
- Simulation detail tiers and bounded active NPC planning for generated/large worlds. Completed in Milestone 27.
- Passive rumor spread, event-based knowledge transfer, known-rumor Story UI, and rumor spread recap logs. Completed in Milestone 28.
- Population groups, aggregate weekly background updates, and compact Background Changes recap logs. Completed in Milestone 29.
- Release verification script, documented benchmark baselines, final generated-world screenshot smoke coverage, and v0.0.3 version bump. Completed in Milestone 30.

Release checklist:

- `powershell -ExecutionPolicy Bypass -File scripts\verify-v0.0.3.ps1`
- `git diff --check`
- Manual desktop smoke:
  - generate `Northbridge Generated Small` with seed `northbridge-001`
  - browse a generated student, generated place, and `PopulationGroup_CampusStudents`
  - resolve a simple rumor plan
  - confirm Story shows rendered text, rumor spread, reactions, and Background Changes
  - save and load the generated world

Benchmark baseline:

- See `docs/v0.0.3_benchmark_baseline.md`.

Roadmap:

- See `docs/v0.0.3_roadmap.md`.

Not included:

- Packaged installers.
- Full mod manager UI.
- Save migrations.
- Million-person full-detail weekly planning.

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

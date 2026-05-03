# Milestone Roadmap

This document tracks the implementation milestones for the text-based, data-driven high-school life simulator.

The milestone order is intentionally incremental. Each step should leave the project runnable, tested, and useful from the CLI before the next system is added.

## Current Status

Completed through Milestone 20.

The current engine can:

- Load core JSON data from `game/Core`.
- Instantiate a runtime world with numeric entity IDs.
- Query available actions for actor-target menus.
- Query full action menus with available and locked entries.
- Build and validate weekly player plans.
- Generate deterministic weekly plans for NPC students.
- Resolve a player-plus-NPC week in deterministic buffered rounds.
- Apply data-driven event reactions and relationship ripples during weekly resolution.
- Validate graph-based and hierarchy-derived travel costs during weekly planning.
- Resolve valid weekly plans into a cloned game state.
- Apply data-defined effects through an effect registry.
- Create grammar output requests and render weekly text from templates.
- Emit structured event records from action effects.
- Match event reactions by event type, tags, observer scope, and relationships.
- Validate data-driven action requirements through a requirement registry.
- Expose compact UI-facing API facade views for summary, inspection, menus, planning, NPC plans, week resolution, knowledge, and save metadata.
- Open a minimal Tauri v2 + Svelte desktop shell that reads real summary data from `game/Core`.
- Browse Now, Self, People, Places, Plan, and Story in a read-only desktop Life Chronicle UI.

Useful smoke commands:

```powershell
cargo run -p sim_cli -- load --data game/Core
cargo run -p sim_cli -- actions --data game/Core --actor Actor_Player --target Actor_Aki
cargo run -p sim_cli -- actions --data game/Core --actor Actor_Aki --target Subject_Math
cargo run -p sim_cli -- plan --data game/Core --actor Actor_Player --pick core.academics.study:Zone_Library
cargo run -p sim_cli -- npc-plan --data game/Core
cargo run -p sim_cli -- plan --data game/Core --actor Actor_Player --pick core.academics.study:Subject_Math --pick core.social.hang_out:Actor_Aki --pick core.self.rest:Actor_Player
cargo run -p sim_cli -- resolve --data game/Core --actor Actor_Player --pick core.academics.study:Subject_Math --pick core.social.hang_out:Actor_Aki --pick core.self.rest:Actor_Player
cargo run -p sim_cli -- resolve-week --data game/Core --actor Actor_Player --pick core.academics.study:Subject_Math --pick core.social.hang_out:Actor_Aki --pick core.self.rest:Actor_Player
cargo run -p sim_cli -- effects --data game/Core
cargo run -p sim_cli -- events --data game/Core
cargo run -p sim_cli -- reactions --data game/Core
cargo run -p sim_cli -- templates --data game/Core
cd apps/chronicle
npm.cmd run build
npm.cmd run tauri -- --help
```

## Completed Milestones

### Milestone 1: Rust Data-Loading Smoke Test

Goal: create the smallest useful Rust foundation.

Delivered:

- Rust workspace with `sim_core` and `sim_cli`.
- Core seed data under `game/Core`.
- JSON loaders for config, components, entities, and actions.
- Runtime world instantiation from entity definitions.
- Structural validation for duplicates and unresolved `Location.parentID`.
- CLI load summary.

Key proof:

- `cargo test`
- `cargo run -p sim_cli -- --data game/Core`
- `cargo run -p sim_cli -- load --data game/Core`

### Milestone 2: Action Affordance Query

Goal: prove target menus can be queried from any entity.

Delivered:

- Typed `TargetQuery`.
- Support for `target`, `allComponents`, `allTags`, `anyTags`, and `allowSelf`.
- World helpers for tags, components, entity lookup, and target matching.
- `LoadedGame::available_actions(actor_def_name, target_def_name)`.
- CLI `actions` subcommand.
- Seed targets for student, self, subject, and study location actions.

Key proof:

- `Actor_Player -> Actor_Aki` returns `Hang Out`.
- `Actor_Player -> Actor_Player` returns `Rest`.
- `Actor_Player -> Subject_Math` returns `Study`.
- `Actor_Player -> Zone_Library` returns `Study`.

### Milestone 3: Weekly Plan Builder And Validator

Goal: let the player build a weekly plan from action-target picks.

Delivered:

- `PlanPickInput`, `WeeklyPlan`, `WeeklyPlanEntry`, and `PlanValidationError`.
- Weekly budget read from `core.weekly_action_economy`.
- Cost validation for `cost.weeklyActions`.
- Validation for unknown actor, target, action, unavailable action-target pairs, and over-budget plans.
- CLI `plan` subcommand.

Key proof:

- Valid three-action plan uses 3 of 5 weekly actions.
- Six valid one-action picks reports budget exceeded.
- Invalid affordances are collected as validation errors.

### Milestone 4: Resolve Valid Weekly Plans With Data Effects

Goal: apply data-defined action effects to a cloned world state.

Delivered:

- Plan resolution API:
  - `LoadedGame::resolve_weekly_plan(actor_def_name, picks)`
  - `PlanResolution`
  - `Command`
  - `StateChange`
  - `ResolutionError`
- Engine primitives for:
  - `modifyComponentField`
  - `modifyRelationshipField`
- Missing numeric fields start at `0`.
- Relationship entities can be created when `createIfMissing` is true.
- Original `LoadedGame` remains unchanged.
- CLI `resolve` subcommand.

Key proof:

- Study increases `Actor_Player.Academics.math`.
- Rest changes `StudentState.stress` and `StudentState.energy`.
- Hang Out modifies the `Actor_Player -> Actor_Aki` relationship.

### Milestone 5: Effect Registry And Effect-Type Validation

Goal: make effect types explicit, data-driven registry entries.

Delivered:

- Effect registry loaded from `game/Core/Effects`.
- `EffectDefinition`.
- Raw registered `ActionEffect { effect_type, data }`.
- Load-time validation that every action effect uses a registered type.
- Engine executor validation for implemented primitives.
- Wasm effect declarations can load but cannot execute yet.
- CLI `effects` subcommand.

Registered core effects:

- `modifyComponentField`
- `modifyRelationshipField`
- `createOutputRequest` was added in Milestone 6.

Key proof:

- Duplicate effect types fail load.
- Unregistered action effects fail load.
- Unknown engine primitives fail load.
- Registered Wasm effects return `UnsupportedEffectExecutor` during resolution.

### Milestone 6: Grammar Templates And Weekly Output Requests

Goal: generate readable weekly text from data-defined templates.

Delivered:

- Template registry loaded from `game/Core/Templates`.
- `TemplateDefinition` and `TemplateVariant`.
- Template validation for duplicate template IDs, duplicate variant IDs, empty variants, and zero total variant weight.
- Engine effect:
  - `createOutputRequest`
- `OutputRequest` and `RenderedText`.
- `PlanResolution.output_requests`.
- `PlanResolution.rendered_text`.
- Deterministic weighted variant selection.
- Grammar placeholders for:
  - `{actor.name}`
  - `{actor.definiteName}`
  - `{target.name}`
  - `{actor.pronoun.possessiveAdjective}`
  - other supported `Description` name/pronoun fields.
- CLI `templates` subcommand.
- CLI `resolve` now prints `Weekly text:`.

Seed templates:

- `core.text.study`
- `core.text.hang_out`
- `core.text.rest`

Key proof:

- Valid Study, Hang Out, Rest plans produce rendered text.
- Missing template references fail resolution clearly.
- Bad placeholders fail resolution clearly.
- Original game state remains unchanged by resolution.

### Milestone 7: Event Log And `emitEvent` Effect

Goal: actions should leave structured facts behind, not only mutate state and render text.

Delivered:

- Load event definitions from `game/Core/Events`.
- `EventDefinition`.
- Registered engine effect `emitEvent`.
- `Command::EmitEvent`.
- `EventRecord`.
- `PlanResolution.events`.
- Support event fields:
  - `sequence`
  - `slot`
  - `action_id`
  - `event_type`
  - `source`
  - `target`
  - `location`
  - `tags`
- `payload`
- Seed events:
  - `core.event.studied`
  - `core.event.socialized`
  - `core.event.rested`
- CLI `events` subcommand.
- CLI `resolve` now prints `Events:`.

Key proof:

- Valid Study, Hang Out, Rest plans emit events in deterministic order.
- Event location resolves from the actor's `Location.parentID`.
- Default event tags and effect tags merge without duplicates.
- Event payload is preserved.
- Unknown event types fail load.
- Bad event refs or tags fail resolution clearly.

### Milestone 8: Requirement Registry And Locked Action Menus

Goal: action availability should explain why actions are unavailable.

Delivered:

- Requirement registry loaded from `game/Core/Requirements`.
- `RequirementDefinition`.
- Raw registered `ActionRequirement { requirement_type, data }`.
- Load-time validation that every action requirement uses a registered type.
- Engine executor validation for implemented primitives.
- Wasm requirement declarations can load but evaluate as locked until scripting exists.
- `LoadedGame::action_menu(actor_def_name, target_def_name)`.
- `ActionMenu`, `ActionMenuEntry`, and `LockedReason`.
- `LoadedGame::available_actions(...)` preserved as an available-only compatibility helper.
- Weekly plan validation now uses the same menu logic and includes locked reasons.
- CLI `actions` now prints `Available:` and `Locked:` sections.
- CLI `actions --available-only` preserves the old concise output.

Registered core requirements:

- `actorHasComponent`
- `actorHasTag`
- `targetHasComponent`
- `targetHasTag`
- `actorFieldAtLeast`
- `relationshipFieldAtLeast`

Key proof:

- `Actor_Player -> Actor_Aki` shows `Hang Out` available and target-query mismatches locked.
- Requirement tests cover actors without `Academics` or `StudentState` as locked action cases.
- Existing player plans remain valid.

### Milestone 9: Travel Graph And Weekly Travel Cost Validation

Goal: long-distance travel should consume actions while nearby travel stays free, driven by config.

Delivered:

- Configurable graph travel rules in `core.travel_rules`.
- Seed `TravelNode` and `Connections` components.
- Directed `Connections.exits` with per-edge `weeklyActions`.
- Load-time validation for connection targets and action `travelPolicy` names.
- `TravelEstimate`.
- `WeeklyPlanEntry` now includes action cost, travel cost, total cost, and optional travel path.
- Weekly planning tracks a virtual current location across valid entries.
- Budget usage counts action cost plus travel cost.
- CLI `plan` and `resolve` show travel breakdowns when travel costs actions.

Core policies:

- `allow_travel_cost`
- `local_only`
- `no_travel_required`

Key proof:

- Travel can add to the action budget when graph edges or travel policies require it.
- Studying `Subject_Math` remains abstract and has no travel cost.
- Sequential plans update virtual location without mutating actor `Location`.
- No-path, local-only blocked travel, missing actor location, invalid config, and over-budget travel are reported clearly.

### Milestone 9.5: Area-Based Travel Cost Defaults

Goal: let modders make travel free inside an area, such as a city, while charging for travel outside it.

Status: superseded by Milestone 9.6. The concept was useful, but `TravelNode.areaID` was too domain-specific for the generic engine.

Delivered:

- `TravelNode.areaID` marks which area a travel node belongs to.
- `core.travel_rules.areaRules.sameAreaWeeklyActions`.
- `core.travel_rules.areaRules.differentAreaWeeklyActions`.
- `Connections.exits` can omit `weeklyActions` and let area rules derive the edge cost.
- Explicit `Connections.exits.*.weeklyActions` still overrides area-derived cost.
- Seed Homeroom and Library are both in `City_Northbridge`, so traveling between them is free.

Key proof:

- `Study -> Zone_Library` now costs 1 action total inside the same city.
- Tests changing Library to another area make the same edge cost 1 travel action.
- Existing explicit edge-cost behavior remains supported.

### Milestone 9.6: Hierarchy-Based Travel Cost Rules

Goal: replace `TravelNode.areaID` with generic hierarchy-based cost rules.

Delivered:

- `TravelScope` component with generic integer `level` and descriptive `scopeType`.
- Seed hierarchy entities:
  - `World_Earth`
  - `Country_Fictional`
  - `City_Northbridge`
  - `LocalArea_NorthbridgeCampus`
- `core.travel_rules.hierarchyRules`.
- Omitted edge costs are derived by comparing the source and target travel nodes' `Location.parentID` chains.
- Explicit `Connections.exits.*.weeklyActions` still overrides hierarchy-derived cost.
- Same ancestor at level `3` costs `0`.
- Different ancestor at level `2` costs `1`.
- Different ancestor at level `1` costs `2`.
- Different ancestor at level `0` costs `4`.
- Invalid `TravelScope.level` fails load.
- Cyclic location hierarchies fail planning with a clear travel config error.

Key proof:

- `Study -> Zone_Library` costs 1 action total inside the same level-3 local area.
- A copied fixture with Library moved under another city costs 2 total actions.
- A copied fixture with Library moved under another country costs 3 total actions.
- Explicit edge costs override hierarchy defaults.
- If no hierarchy rule matches, `defaultEdgeWeeklyActions` is used.

### Milestone 10: NPC Weekly Plan Generation

Goal: non-player students should start using the same action system as the player.

Delivered:

- `LoadedGame::npc_actor_def_names()`.
- `LoadedGame::build_npc_weekly_plan(actor_def_name)`.
- `LoadedGame::build_npc_weekly_plans()`.
- `NpcWeeklyPlan`, `NpcPlanSelection`, and `NpcPlanningError`.
- NPC discovery finds entities tagged `student` and excludes entities tagged `player`.
- Action-level `aiScoring` drives deterministic candidate ranking.
- NPC planning reuses `action_menu` and `build_weekly_plan`, so requirements, target queries, travel, and budget rules remain authoritative.
- Seed Aki now has `StudentState` and `Academics`, allowing Study and Rest.
- CLI `npc-plan` subcommand with optional `--actor` and `--show-candidates`.

Supported `aiScoring` fields:

- `baseScore`
- `repeatPenalty`
- `targetTagScores`
- `targetDefNameScores`
- `actorFieldScores`

Key proof:

- `cargo run -p sim_cli -- npc-plan --data game/Core` prints Aki's valid 5-action plan.
- `cargo run -p sim_cli -- npc-plan --data game/Core --actor Actor_Aki --show-candidates` prints selected scores and candidate count.
- NPC plans are generated only; they are not resolved or saved yet.

### Milestone 11: Round-Based Weekly Resolution

Goal: resolve one action slot at a time across multiple actors instead of resolving one actor's entire week alone.

Delivered:

- `LoadedGame::build_weekly_schedule(player_actor_def_name, player_picks)`.
- `LoadedGame::resolve_week(player_actor_def_name, player_picks)`.
- `WeeklySchedule`, `ScheduledActorPlan`, `WeekResolution`, `RoundResolution`, and `ActorRoundResolution`.
- Player plan validation plus deterministic NPC plan generation before week resolution.
- Player-first actor ordering, followed by NPC order from `npc_actor_def_names()`.
- Buffered round resolution:
  - generate every actor's commands for a slot from the beginning-of-round state;
  - apply the round buffer after command generation;
  - render weekly text from the post-round cloned state.
- Round-grouped and flat commands, events, state changes, output requests, rendered text, and resolution errors.
- CLI `resolve-week` subcommand.

Key proof:

- The player and Aki resolve slot 1 before either actor reaches slot 2.
- Event sequence numbers are deterministic across the full week.
- The original loaded game remains unchanged.
- Invalid player plans stop before resolution.
- NPC planning failures are surfaced clearly.
- Failed rounds do not commit partial round changes to the cloned resolved game.

### Milestone 12: Event Reactions And Relationship Ripples

Goal: entities can react to events produced by actions.

Delivered:

- Reaction registry loaded from `game/Core/Reactions`.
- `ReactionDefinition`, `ReactionTrigger`, `ReactionObserverQuery`, and `ReactionRelationshipRequirement`.
- `ReactionRecord`.
- `WeekResolution.reactions`.
- `RoundResolution.reactions`.
- Load-time validation for duplicate reaction IDs, unknown trigger event types, invalid timings, invalid observer scopes, unregistered effects, and unsupported reaction effects.
- Trigger matching by event type, action ID, all tags, and any tags.
- Observer scopes:
  - `sameLocation`
  - `participants`
  - `hasTag`
  - `sharesAnyTagWith`
- Observer filters for tags, components, source exclusion, and target exclusion.
- Relationship requirements between `observer`, `source`, and `target`.
- Reaction timings:
  - `sameRoundPost`
  - `nextRoundStart`
- CLI `reactions` subcommand.
- CLI `resolve-week` now prints `Reactions:` per round.

Seed reactions:

- `core.reaction.social_reciprocity`: the target of a social action gains familiarity toward the source.
- `core.reaction.academic_respect`: same-location student observers gain respect toward someone they see studying.

Key proof:

- Social reciprocity creates or modifies `target -> source` familiarity.
- Academic observation applies as a delayed `nextRoundStart` respect ripple.
- Reaction records are deterministic and flattened across the full week.
- Single-actor `resolve` remains a direct-action debugger with no reactions.

### Milestone 13: Inspection View Models

Goal: expose UI-ready inspection data without making Tauri yet.

Delivered:

- `LoadSummaryView` for loaded config, component, registry, entity, and action summaries.
- `EntityInspectionView` for identity, kind, tags, parent location, children, relationships, components, and optional action menu data.
- Relationship inspection shows incoming/outgoing direction and preserves raw relationship fields for modded stats.
- `LoadedGame::load_summary_view()`.
- `LoadedGame::inspect_entity(entity_def_name, actor_context)`.
- CLI `inspect` subcommand.
- Human-readable inspection output by default.
- `--json` output for exact serialized view models.

Example commands:

```powershell
cargo run -p sim_cli -- inspect --data game/Core --entity Actor_Aki
cargo run -p sim_cli -- inspect --data game/Core --entity Zone_Library
cargo run -p sim_cli -- inspect --data game/Core --entity Actor_Aki --actor Actor_Player
cargo run -p sim_cli -- inspect --data game/Core --entity Zone_Library --actor Actor_Player --json
```

Key proof:

- The player can inspect a student and see tags, location, components, relationships, and target actions.
- The player can inspect a location and see its travel/location components.
- Inspection is still omniscient; player knowledge filtering remains future work.

## Next Milestones

### Milestone 14: Save And Load Runtime State

Goal: resolved worlds can be persisted and loaded.

Delivered:

- `SaveData`, `SaveClock`, and active mod metadata.
- `CURRENT_SAVE_VERSION = 1`.
- `LoadedGame.clock`.
- `LoadedGame::to_save_data()`.
- `LoadedGame::from_save_data(...)`.
- `save_game_to_path(...)`.
- `load_game_from_path(...)`.
- Full-week `resolve_week` advances `tick` and `week`.
- Single-actor `resolve` remains a debugger and does not advance the clock.
- Save load rebuilds world indexes.
- CLI `save-resolve` subcommand.
- CLI `load-save` subcommand with optional inspection and JSON output.

Important rule:

- Save files store runtime state, not rebuilt indexes.

Key proof:

- A resolved week can be saved as JSON and loaded back through core data.
- Loaded saves preserve component changes and newly created relationship entities.
- Loaded saves can be inspected through Milestone 13 view models.
- Unsupported save versions and malformed runtime references fail clearly.

### Milestone 15: High-School Content Slice With Rumor Prototype

Status: completed.

Goal: expand from smoke-test data to the first larger high-school slice and pull a small rumor loop forward.

Delivered:

- 20 students, including `Actor_Player`, `Actor_Aki`, and 18 additional classmates.
- 4 staff members.
- 6 playable locations connected by the travel graph.
- 4 clubs/groups and 5 school subjects.
- 7 additional opaque content components: `StudentProfile`, `StaffProfile`, `SocialProfile`, `Reputation`, `Knowledge`, `Club`, and `Rumor`.
- 15 total actions covering self care, social contact, subject study, teacher talk, clubs, lunch, sports, and rumors.
- Expanded events and grammar templates, with one template definition and at least two variants per action.
- Relationship data for classmates, staff, clubs, friendships, rivalries, clubmate ties, and teacher respect.
- Rumor prototype:
  - `Rumor_Kenji_Courtyard_Argument`.
  - `Knowledge.kenjiCourtyardArgument`.
  - `Look For Rumors` increases actor knowledge and rumor heat.
  - `Share Rumor` is locked until the actor knows the rumor, then modifies gossip/familiarity and emits text/events.

Important rule:

- Inspection remains omniscient; player-limited knowledge filtering is still future work.

Key proof:

- Existing CLI commands still load, inspect, plan, resolve, resolve full weeks, create NPC plans, and save/load the expanded runtime state.
- All 19 non-player students generate deterministic valid NPC plans.

### Milestone 16: Actor-Based Knowledge Filtering And Rumor Actions

Status: completed.

Goal: add the first actor-perspective information layer on top of the expanded high-school slice.

Delivered:

- Knowledge topic registry loaded from `game/Core/Knowledge`.
- Knowledge topics map to opaque `Knowledge` component fields and can reference related rumor entities.
- Known-only inspection through `inspect_entity_known_to(...)`.
- Known-only action menus through `action_menu_known_to(...)`.
- Omniscient inspection, action menus, planning, and resolution remain available for debugging and simulation.
- Knowledge redactions can hide unknown rumor entities, relationship fields, and gated actions.
- New CLI `knowledge` command.
- `inspect --known-only --actor ...` and `actions --known-only --actor ...`.
- Additional neutral rumor content:
  - `Rumor_Kenji_Courtyard_Argument`.
  - `Rumor_Aki_Library_StudyGroup`.
  - `Rumor_Coach_Sports_Tryouts`.
- Additional rumor actions:
  - `Ask About Aki's Study Group`.
  - `Listen For Tryout Rumor`.
  - `Ignore Rumor`.
  - `Confront Kenji`.
- Same-week validation can account for earlier valid state-changing picks, so a player can discover a rumor and then pick a newly unlocked rumor action in the same weekly plan.

Important rules:

- Knowledge filtering is actor-based, not player-hardcoded.
- Unknown details are hidden instead of exposed as spoilers.
- Rumor flow is still action-based only.
- Passive rumor spread, rumor heat decay, event-driven knowledge transfer, player memory UI, and Tauri integration remain future work.

Key proof:

- Actor knowledge changes through existing data effects and survives save/load.
- Known-only menus hide rumor actions before discovery and reveal them after the observing actor knows the topic.
- Known-only inspection hides unknown rumor entities and redacted fields while omniscient APIs still show full authoring/debug data.

### Milestone 17: Tauri API Preparation

Status: completed.

Goal: prepare `sim_core` for a future Tauri display layer without creating the Tauri app yet.

Delivered:

- Tauri-ready request and response view models in `sim_core`.
- UI-facing facade methods for:
  - game summary
  - entity panels
  - action menus
  - actor knowledge
  - weekly plan previews
  - NPC plan reports
  - single-actor resolution reports
  - full-week resolution reports
- Compact report views for plans, schedules, rounds, event logs, rendered text, reactions, changes, and errors.
- Stable `ApiErrorView` with `code`, `message`, and structured `details`.
- JSON CLI smoke output for `load`, `knowledge`, `actions`, `plan`, `npc-plan`, `resolve`, and `resolve-week`.

Important rules:

- The API facade lives inside `sim_core`; no `sim_api` crate yet.
- No Tauri app, commands, frontend, or window shell is included in this milestone.
- Existing engine-native debug APIs remain available.
- UI-facing reports do not embed `LoadedGame`, `World`, or rebuilt indexes.

Key proof:

- Future Tauri commands can call facade methods instead of assembling CLI output or serializing engine internals.
- `resolve-week --json` returns a report view with schedule, rounds, events, reactions, changes, text, errors, and final clock.

## v0.0.2 Planned Milestones

The next release target is the first desktop-facing Life Chronicle prototype.

See:

- `docs/v0.0.2_roadmap.md`
- `docs/ui_architecture.md`
- `docs/design_system.md`

### Milestone 18: Life Chronicle UI Architecture And Design System

Status: completed.

Goal: define the life-stage-neutral UI architecture and high-school MVP design skin before implementing Tauri.

Delivered:

- `docs/ui_architecture.md`.
- `docs/design_system.md`.
- Life Chronicle navigation model: Now, Self, People, Places, Plan, and Story.
- High-school MVP skin mapping without making the whole UI school-only.
- Tauri command bridge rules over the Milestone 17 API facade.
- Frontend state and plan-pick boundaries.
- Reusable component patterns for pages, section navigation, entity lists, detail sheets, action cards, plan slots, recaps, knowledge rows, and error banners.

Important rule:

- Milestone 18 is documentation and product architecture only; no Tauri app or frontend code is included.

### Milestone 19: Tauri Shell And Command Bridge

Status: completed.

Goal: create the minimal desktop app shell and expose the Milestone 17 API facade through Tauri commands.

Delivered:

- Tauri v2 + Svelte + TypeScript app scaffold in `apps/chronicle`.
- `apps/chronicle/src-tauri` added to the Rust workspace.
- Tauri Rust crate depends on `sim_core` by path.
- Rust-owned app state stores the current `LoadedGame`, data root, and optional save path.
- Default startup data root resolves to repo `game/Core`.
- Tauri commands wrap the Milestone 17 facade:
  - load game
  - game summary
  - entity panel
  - action menu
  - knowledge panel
  - plan preview
  - NPC plans
  - resolve week
  - save game
  - load save
- `resolve_week` replaces the server-owned runtime state with the resolved game.
- `load_save` replaces the runtime state with the loaded save game.
- `SaveSummaryView` gives save/load UI code compact metadata without exposing saved entities.
- Minimal Life Chronicle shell renders Now, Self, People, Places, Plan, and Story sections.
- The Now page shows real `api_game_summary()` data through a frontend invoke client.

Important rule:

- Frontend code calls the Tauri API client only; it does not reimplement simulation, requirements, travel, knowledge filtering, NPC planning, or resolution.

Key proof:

- `cargo check --workspace`
- `npm.cmd run build`
- `npm.cmd run tauri -- --help`

### Milestone 20: Read-Only Chronicle Browser

Status: completed.

Goal: render Now, Self, People, Places, Plan, and Story as read-only UI pages.

Delivered:

- UI-safe entity directory facade in `sim_core`.
- Tauri `entity_directory` command.
- Typed Svelte API contracts for summary, directory, inspection, knowledge, action menus, and plan preview.
- Read-only Life Chronicle sections:
  - Now
  - Self
  - People
  - Places
  - Plan
  - Story
- Known-only browsing by default for the active actor.
- People and Places directories sourced from `sim_core`, not hardcoded frontend defNames.
- Entity detail sheets with tags, location, children, components, relationships, and action previews.
- Story page with knowledge/rumor visibility that does not inspect hidden rumor entities.
- Plan page placeholder that shows budget but does not mutate picks.

Important rule:

- Milestone 20 is browse-only; weekly plan editing starts in Milestone 21.

Key proof:

- `cargo test`
- `npm.cmd run build`
- `npm.cmd run tauri -- --help`

### Milestone 21: Weekly Planner UI

Status: completed.

Goal: build a UI for selecting targets, adding action picks, and validating a weekly plan.

Delivered:

- Draft-aware plan action menu facade in `sim_core`.
- Tauri `plan_action_menu` command.
- Planner page target browser for People, Places, Clubs, Subjects, and Rumors.
- Draft picks stored in frontend state only as action/target intent.
- Frontend API client converts draft picks to `PlanPickInput` only at the command boundary.
- Available/locked action cards sourced from draft-aware known-only menus.
- Add, remove, move up, and move down controls for draft picks.
- Live plan validation through the `plan_preview` command.
- Plan slots show action cost, travel cost, total cost, and travel path when available.
- Prior valid state-changing picks affect later draft menus, so `Look For Rumors` can unlock `Confront Kenji` in the same draft week.

Important rules:

- The Plan page mutates only local frontend draft picks.
- No week resolution, save/load UI, or Rust-owned world mutation is included yet.
- Frontend code does not compute requirements, travel, knowledge, costs, or validity.

Key proof:

- The player can build and reorder a weekly draft in the desktop app.
- Over-budget or invalid drafts show API validation messages.
- Known-only draft menus keep rumor actions hidden until an enabling prior pick changes the cloned validation state.

### Milestone 22: Resolve Week, Chronicle Recap, And Save/Load UI

Status: completed.

Goal: complete the first graphical playable loop: plan, resolve, read recap, save, and load.

Delivered:

- `Resolve Week` flow on the Plan page.
- Valid draft plans can be committed through the existing Rust-owned Tauri `resolve_week` command.
- Successful resolution stores a session `lastResolution`, clears the local draft, refreshes visible state from Rust, and opens Story.
- Story page renders the latest week as a Chronicle recap with:
  - final week/tick
  - player plan budget summary
  - NPC plan count
  - round-by-round rendered text
  - events
  - reactions
  - notable stat and relationship changes
- Save/load strip with editable JSON paths.
- Relative save/load paths resolve under the workspace root in development.
- Save success shows version, week, and entity count.
- Load success replaces Rust-owned state, clears the draft and recap, refreshes known-only browser data, and keeps the app in player-facing mode.
- Frontend API contracts now type NPC plan and week resolution reports instead of using broad unknown views.

Important rules:

- The frontend still never computes validation, resolution, NPC planning, save/load, travel, requirements, or knowledge filtering.
- `lastResolution` is session UI state only; save files persist runtime world state, not recap history.
- No native file picker or packaged installer work is included.

Key proof:

- A player can build a plan, resolve it, read the recap, save the result, and load the saved runtime state back into the app.

### Milestone 23: UI Quality Pass For v0.0.2

Status: completed.

Goal: polish the first UI prototype enough to tag `v0.0.2`.

Delivered:

- Responsive desktop and narrow-desktop layout pass.
- Top bar, save/load strip, section nav, browser grids, planner grid, recap columns, and plan slots wrap or stack cleanly.
- Visible focus states for buttons, inputs, summaries, filters, directory rows, planner controls, and section navigation.
- Clearer disabled/invalid text for plan resolution.
- Non-destructive save/load status and error messages.
- Deterministic frontend smoke mode for representative browser-only rendering.
- Playwright screenshot smoke script covering Now, Self, People, Places, Plan, and Story at two desktop widths.
- README and release docs updated with the v0.0.2 verification checklist.

Important rules:

- No simulation rules, content, save format changes, native file picker, packaged installer, or major redesign were added.
- Smoke mode is frontend-only verification and does not replace Rust/Tauri integration checks.

Key proof:

- The app can be verified with Rust tests, frontend build, Tauri debug build, and screenshot smoke before tagging `v0.0.2`.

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

The first playable school loop should be considered reached when:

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

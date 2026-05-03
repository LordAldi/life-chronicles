# Life Chronicle UI Architecture

## Purpose

The UI should make the simulator feel like a person living through a world, not like an admin database. The architecture is called the **Life Chronicle**: a reusable interface model for inspecting a life, planning choices, and reading consequences.

The current content is high-school focused, but the navigation should also fit later life stages such as college, work, family, civic life, and legacy.

## Core Metaphor

The player is reading and shaping a Life Chronicle.

The chronicle has stable sections:

- **Now**: the current situation.
- **Self**: identity, state, knowledge, and personal history.
- **People**: relationships, groups, and social circles.
- **Places**: reachable spaces and institutions.
- **Plan**: upcoming weekly choices.
- **Story**: events, rumors, reactions, memories, and recaps.

For the high-school MVP, these become:

- Now: this week at Northbridge.
- Self: student profile.
- People: classmates, staff, clubs.
- Places: campus.
- Plan: weekly school-life planner.
- Story: rumors, school events, and journal recap.

## Application Layers

### Core Engine

`sim_core` owns all rules, validation, resolution, data loading, knowledge filtering, NPC planning, and save/load.

The frontend must not duplicate these systems.

### API Facade

The UI should call the Milestone 17 facade methods:

- `api_game_summary`
- `api_entity_panel`
- `api_action_menu`
- `api_knowledge`
- `api_plan_preview`
- `api_npc_plans`
- `api_resolve_week`

Tauri commands should wrap these methods and return their serializable views.

### Tauri Command Bridge

Milestone 19 should expose one Tauri command per facade operation. Commands should accept request objects that mirror the `sim_core` API request views and return the matching response views or `ApiErrorView`.

The command bridge should be thin:

- no gameplay validation
- no action requirement checks
- no travel calculation
- no knowledge filtering logic
- no NPC planning logic
- no manual world/index serialization

If the frontend needs a new panel shape, the preferred fix is to add a new facade view in `sim_core`, then expose it through Tauri.

### Frontend Stack

The `v0.0.2` desktop shell uses Svelte + TypeScript inside Tauri v2. Frontend modules should call a small typed invoke client and should not import, mirror, or reinterpret Rust engine internals.

### Frontend State

The frontend should keep only UI state and player intent:

- active actor
- selected section
- selected entity
- known-only mode
- weekly plan draft
- last resolution report
- save/load status

Weekly plan draft entries should remain:

- `actionID`
- `targetDefName`

The frontend should ask the core to validate drafts rather than interpreting action rules.

The frontend should treat the loaded game as server-owned state behind the Tauri bridge. UI state may cache the latest response views, but it should refresh them after resolving or loading a save.

## Primary Screens

### Now

Shows the current moment:

- week and tick
- active actor
- current location
- energy, stress, and notable stats
- known rumor count
- latest recap summary after a week resolves

### Self

Shows the active actor:

- identity and profile
- student state
- academics
- knowledge topics
- relationships involving the actor
- known-only redactions by default

### People

Shows people and social entities:

- classmates
- staff
- clubs or groups
- relationship snippets
- action menu for selected target

### Places

Shows locations:

- campus locations in the high-school skin
- reachable places
- child entities
- actions tied to the selected place

### Plan

Shows weekly intent:

- action slots
- selected target and action per slot
- action cost
- travel cost
- total budget
- validation errors
- resolve button

### Story

Shows consequences:

- rendered weekly text
- round-by-round action summary
- events
- reactions
- stat and relationship changes
- rumors and discovered knowledge

## Entity Inspection Pattern

Entity inspection should appear as a detail sheet, not a database page.

The sheet should show:

- title and kind
- tags as quiet labels
- location
- key components rendered as readable groups
- relationships
- actions available from the current actor

Raw JSON can exist behind a debug affordance later, but the default UI should render authored data as life records.

## Action Pattern

Actions should appear as choice cards:

- display name
- category
- cost
- target
- available or locked state
- first locked reason when unavailable

Available actions can be added to the weekly plan. Locked actions are visible only when the API says they are visible for the current knowledge perspective.

## Resolution Pattern

A resolved week should be read first as a Chronicle recap.

Priority order:

1. Rendered text.
2. Important changes.
3. Events and reactions.
4. Round details.
5. Debug data only when explicitly requested.

## Data Flow

Typical loop:

1. Load summary.
2. Select active actor.
3. Browse People/Places/Self/Story.
4. Inspect an entity known to the actor.
5. Request action menu for actor and target.
6. Add action-target pick to plan draft.
7. Preview plan.
8. Resolve week.
9. Refresh summary and selected panels from resolved state.
10. Save if desired.

## Architecture Rules

- No screen should depend on `World` indexes.
- No screen should parse raw component data for rules.
- No screen should assume every game is high school.
- High-school labels are allowed in copy and grouping, not in core navigation.
- If the UI needs new data, add it to the facade instead of reaching around it.
- Player-facing screens should default to known-only views.
- Omniscient or raw JSON views should be developer/debug affordances, not the normal play surface.

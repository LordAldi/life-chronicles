# Implementation Roadmap

For the concrete milestone-by-milestone implementation ledger, see [milestones.md](milestones.md).

## 1. Current Direction

The first playable version should focus on a high-school life and society simulator.

The player controls one student. The rest of the school continues independently: students study, join clubs, form friendships, spread rumors, compete, fail classes, recover, change reputations, and pursue their own goals.

The simulation should feel like a management-sim database where every person has inspectable data, but the player experiences the world through one character's knowledge.

## 2. Technology Direction

### 2.1 Core Language

Use Rust for the simulation engine.

Reasons:

- Strong fit for deterministic ECS simulation.
- Excellent data validation ecosystem with `serde`.
- Good save/load reliability.
- Good performance for large world state.
- Good Wasm host support through `wasmtime`.
- Works naturally with Tauri later because Tauri uses Rust on the backend.

### 2.2 UI Direction

Use Tauri later for the main display.

The first implementation should still start with a CLI runner because it is faster for testing the simulation loop.

Recommended shape:

```text
sim_core
  Rust library containing ECS, data loading, actions, events, grammar, save/load.

sim_cli
  Small command-line frontend for early testing.

sim_tauri
  Later Tauri app using the same sim_core library.
```

The UI should not own simulation rules. It should query the core engine for state, actions, reports, and menus.

## 3. High-School MVP

### 3.1 MVP Fantasy

The first version should answer this question:

```text
Can one student live through a week at school while everyone else also makes autonomous choices?
```

The player should be able to:

- Inspect students and locations.
- Pick 5 weekly actions.
- Target actions at people, places, subjects, clubs, or rumors.
- Resolve the week.
- Read a knowledge-limited weekly summary.
- See relationships, reputation, grades, stress, and rumors change.

### 3.2 MVP World

Recommended starting content:

```text
One high school.
One playable grade.
20 named students.
4 staff members.
6 locations.
4 clubs or social groups.
5 subjects.
One exam period pressure.
One rumor system.
One weekly chronicle.
```

Locations:

```text
Homeroom
Classroom Wing
Cafeteria
Library
Courtyard
Sports Field
```

Groups:

```text
Student Council
Literature Club
Sports Club
Study Group
```

Subjects:

```text
Math
Science
Literature
History
Physical Education
```

### 3.3 MVP Character Data

Each student should have inspectable data.

```text
Identity
Description
Grade year
Homeroom
Traits
Skills
Academic stats
Social stats
Stress
Energy
Reputation
Club membership
Relationships
Recent memories
Known rumors
Weekly plan
```

Example academic stats:

```json
{
  "Academics": {
    "math": 52,
    "science": 61,
    "literature": 74,
    "history": 48,
    "physicalEducation": 67
  }
}
```

Example social stats:

```json
{
  "SocialProfile": {
    "confidence": 42,
    "popularity": 31,
    "discipline": 55,
    "kindness": 64
  }
}
```

### 3.4 MVP Relationships

Start with a compact relationship model.

```json
{
  "Relationship": {
    "sourceID": "Actor_Player",
    "targetID": "Actor_Aki",
    "trust": 35,
    "familiarity": 40,
    "affection": 20,
    "rivalry": 5,
    "respect": 25,
    "tags": ["Classmate"]
  }
}
```

This can support friends, rivals, clubmates, crushes, classmates, and teachers without changing the engine.

### 3.5 MVP Action Economy

Default weekly action count:

```text
5 actions per week.
```

This remains configurable in core data.

High-school examples:

```text
Study Subject
Attend Club
Hang Out With Student
Visit Location
Ask For Help
Help Someone Study
Practice Sport
Work On Project
Investigate Rumor
Spread Rumor
Rest
Apologize
Confront
Join Club
Talk To Teacher
```

### 3.6 MVP Targeted Menus

The UI should query actions from any entity menu.

Student menu:

```text
Hang Out
Study Together
Ask For Help
Help Study
Apologize
Confront
Share Rumor
Invite To Club
```

Location menu:

```text
Cafeteria
  Eat Lunch With Someone
  Look For Rumors
  Hang Out

Library
  Study Subject
  Work On Project
  Search Records

Sports Field
  Practice Sport
  Attend Club
  Watch Practice
```

Subject menu:

```text
Study
Ask Teacher For Help
Help Classmate
Prepare For Exam
```

Club menu:

```text
Attend Meeting
Practice
Volunteer
Socialize With Members
Run For Position
```

Rumor menu:

```text
Investigate
Share
Suppress
Confront Subject
Ignore
```

## 4. First Playable Loop

The first CLI loop can be simple.

```text
Week 1, Spring

You are a first-year student at Northbridge High.
Actions remaining: 5

1. Inspect people
2. Inspect locations
3. Inspect clubs
4. Inspect rumors
5. Choose self action
6. Review weekly plan
7. Start week
```

Example player plan:

```text
1. Study Math at the Library
2. Hang Out with Aki at the Cafeteria
3. Attend Literature Club
4. Investigate the rumor about Kenji
5. Rest
```

After resolution:

```text
Week 1 Summary

You spent two afternoons preparing for Math and felt a little more confident.
Aki seemed warmer toward you after lunch.
Rumors about Kenji spread through the cafeteria, though you could not confirm the details.
The Literature Club began planning a spring anthology.
Your stress fell slightly by the end of the week.
```

## 5. Implementation Phases

### Phase 0: Project Skeleton

Create the Rust workspace.

```text
/crates
  /sim_core
  /sim_cli
/game
  /Core
    /Config
    /Components
    /Defs
    /Actions
    /Templates
    /Schemas
  /Saves
/docs
```

Deliverables:

- Rust workspace compiles.
- `sim_core` exposes a small public API.
- `sim_cli` can load a data directory path.

### Phase 1: Data Loader

Build definition loading before simulation.

Deliverables:

- Load JSON definitions.
- Load component registry files.
- Load config files.
- Resolve `defName` references.
- Instantiate a starting world.
- Print loaded entity count.

Skip advanced patches at first if needed, but design the loader so patching can be added cleanly.

### Phase 2: ECS World

Implement entity and component storage.

Deliverables:

- Entity creation.
- Native components.
- Opaque JSON components.
- Component queries.
- Basic indexes:
  - component name to entities
  - `defName` to entity
  - location parent to children
  - tag to entities

### Phase 3: Action Registry And Affordances

Implement action definitions and menu queries.

Deliverables:

- Load action JSON.
- Match valid targets by component/tags.
- Evaluate simple requirements.
- Return available and locked actions.
- Support action costs.
- Support target entity menus.

This is the first point where the design starts feeling like a game.

### Phase 4: Weekly Planning

Implement the weekly action economy.

Deliverables:

- Configurable base action count.
- Player weekly plan.
- NPC weekly plan generation using simple scoring.
- Late validation before resolution.
- Action slots and action rounds.

For the first pass, NPC planning can be simple and deterministic.

### Phase 5: Commands And Events

Implement command buffering and event routing.

Deliverables:

- Command buffer.
- Event queue.
- Deterministic event ordering.
- Relationship modification command.
- Component field modification command.
- Output request command.

### Phase 6: Grammar Output

Implement text templates and variation.

Deliverables:

- Load template JSON.
- Resolve bindings.
- Resolve names and pronouns.
- Pick weighted variants.
- Avoid repeating variants if recent memory exists.
- Generate weekly chronicle lines.

Start with English only, but keep templates data-driven.

### Phase 7: High-School Content Slice

Create the first playable content.

Deliverables:

- 20 student definitions.
- 4 staff definitions.
- 6 location definitions.
- 4 club definitions.
- 5 subject definitions.
- 10 to 15 action definitions.
- 20 to 30 text templates.

### Phase 8: Save And Load

Add persistence.

Deliverables:

- Save current world.
- Load current world.
- Save tick/calendar.
- Save player plan if needed.
- Rebuild indexes on load.

### Phase 9: Tauri UI Preparation

Do not build the full UI yet. Prepare the API boundary.

Deliverables:

- `sim_core` API returns serializable view models.
- Actions can be queried as UI-ready objects.
- Weekly reports are serializable.
- World inspection data is serializable with knowledge filtering.

Later Tauri screens can call this API.

## 6. Suggested Rust Workspace

```text
life_sim/
  Cargo.toml
  crates/
    sim_core/
      Cargo.toml
      src/
        lib.rs
        world/
        defs/
        components/
        actions/
        turns/
        events/
        commands/
        grammar/
        saves/
    sim_cli/
      Cargo.toml
      src/
        main.rs
  game/
    Core/
      Config/
      Components/
      Defs/
      Actions/
      Templates/
      Schemas/
    Saves/
  docs/
```

## 7. Suggested Initial Crates

Keep dependencies small at first.

Useful starting crates:

```text
serde
serde_json
anyhow
thiserror
indexmap
rand
clap
```

Consider later:

```text
jsonschema
wasmtime
tauri
tracing
uuid
```

For ECS, two reasonable options:

```text
Use an existing ECS crate
  Faster to get moving, but opaque JSON components may need adapter code.

Build a small custom ECS-like storage
  Better fit for opaque data and modded components, probably enough for this game.
```

Recommendation for the prototype:

```text
Build a small custom ECS-like storage first.
```

The simulation is data-heavy and turn-based, not a real-time renderer. A custom storage layer will be easier to make mod-friendly.

## 8. First Content Data

Recommended first entities:

Students:

```text
Player
Aki
Mina
Kenji
Sara
Daichi
Yuna
Hiro
Mei
Riku
```

Staff:

```text
Ms. Tanaka, homeroom teacher
Mr. Ito, math teacher
Coach Sato
Librarian Mori
```

Locations:

```text
Northbridge High
Homeroom 1-A
Cafeteria
Library
Courtyard
Sports Field
```

Clubs:

```text
Literature Club
Sports Club
Student Council
Study Group
```

Initial rumor:

```text
Someone saw Kenji arguing near the courtyard after class.
```

## 9. First Success Criteria

The first milestone is successful when:

- The player can select 5 actions.
- At least 10 NPCs select their own actions.
- A week resolves in rounds.
- At least one relationship changes.
- At least one academic stat changes.
- At least one rumor can spread or be investigated.
- The weekly summary uses grammar templates with variants.
- The player can inspect at least one student and one location.
- The simulation can be saved and loaded.

## 10. Decisions Captured

Current decisions:

- MVP setting: high school.
- Player role: one student.
- Core language: Rust.
- Future UI: Tauri.
- First interface: CLI runner.
- Turn scale: one week.
- Default action count: 5.
- Action count is configurable.
- Nearby travel is free.
- Long-distance travel costs action points.
- All travel rules are configurable.
- Text uses grammar templates with variations.
- NPCs use the same action system as the player.

## 11. Next Immediate Task

The next immediate task should be:

```text
Plan and implement Milestone 11: round-based weekly resolution.
```

Minimum next code goal:

```text
sim_cli resolve-week --data game/Core

Output should resolve the player plan and generated NPC plans one slot at a time,
preserving deterministic actor order and per-round reports.
```

This should reuse the player plan, NPC plan, command, event, and grammar systems already in place.

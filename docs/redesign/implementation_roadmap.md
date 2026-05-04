# Implementation Roadmap

## Phase 1: Documentation And Contracts

Goal: make the restart decision-complete before rewriting UI.

Acceptance:

- redesign docs exist under `docs/redesign`
- docs index links to the redesign folder
- read model contracts are documented
- existing docs remain available as historical/reference material

## Phase 2: Read Model Facade

Goal: add player-facing screen APIs while retaining debug inspection APIs.

Add facade methods in `sim_core`:

- `api_today_view`
- `api_activity_board_view`
- `api_entity_page_view`
- `api_week_plan_view`
- `api_story_feed_view`

Expose matching Tauri commands and TypeScript functions.

Acceptance:

- each method takes an actor perspective
- methods default to known-only player-facing behavior
- entity page view returns a typed page kind
- no new player read model exposes raw component maps
- current generic APIs still work

## Phase 3: Today Loop Slice

Goal: make the first screen feel playable.

Implement:

- `Today` route using `today_view`
- status strip
- scene card
- choice/action cards
- recent change chips
- entity links

Acceptance:

- player can open the app and understand what to do next
- no registry totals or raw component labels appear on Today
- choices can append to the existing weekly draft
- linked entities open entity pages

## Phase 4: Activity Board And Plan

Goal: make planning feel like spending life moments, not editing a task list.

Implement:

- `Activity Board` using `activity_board_view`
- `Plan` using `week_plan_view`
- friendly budget language
- action grouping by player intent

Acceptance:

- adding/removing picks still uses engine validation
- frontend stores only action-target picks
- locked reasons are readable
- plan can still resolve through the existing engine

## Phase 5: Entity Pages

Goal: keep FM-style depth while presenting RPG-like pages.

Implement:

- typed entity page renderer for person, place, rumor, group, subject, generic
- person relationship/memory/facts sections
- place activity/local hooks sections
- rumor heat/subject/location/spread sections
- debug drawer for raw inspection when needed

Acceptance:

- person/place/rumor pages no longer show raw `Records`
- entity links are consistent across Today, Story, and pages
- unavailable or unknown details use safe empty states

## Phase 6: Story Feed And Outcomes

Goal: make consequences readable before detailed logs.

Implement:

- `Story` route using `story_feed_view`
- outcome summary after resolve
- consequence chips
- detailed logs behind debug/details affordances

Acceptance:

- resolved week first reads as story, then as data
- important changes are visible without opening raw logs
- linked entities open the same typed entity pages

## Verification

Run before considering the redesign slice complete:

```powershell
cargo fmt --all -- --check
cargo test
cd apps/chronicle
npm.cmd run build
npm.cmd run smoke:screenshots
```

Screenshot smoke coverage should include:

- Today
- Activity Board
- Person page
- Place page
- Rumor page
- Plan
- Story


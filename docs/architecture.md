# Text-Based, Data-Driven Life Simulator Architecture

## Table Of Contents

1. Purpose
2. Core Principles
3. High-Level Architecture
4. Entity Identity Model
5. Definitions And Instances
6. ECS Model
7. Component Storage
8. Component Registry
9. Mod Loading Pipeline
10. Configuration System
11. Weekly Tick Model
12. Action Economy
13. Action Registry
14. Affordance System
15. Player Weekly Plan
16. NPC Autonomy
17. Spatial Model
18. Travel System
19. Late Validation
20. Command Buffer
21. Event Bus
22. Reactions
23. Perception And Knowledge
24. Relationship Graph
25. Character Data Model
26. Simulation Detail Tiers
27. Population Groups
28. Society Entities
29. Projects
30. Storylets
31. Script Runtime
32. Query System
33. Text And Grammar System
34. Weekly Chronicle
35. Save System
36. Determinism
37. Debugging And Mod Tools
38. Suggested Project Structure
39. First Prototype Scope
40. Key Design Decisions So Far
41. Open Design Questions

## 1. Purpose

This document describes the architecture for a macro-scale, text-based, turn-based life and society simulator.

The game is a living world database where every person, place, faction, object, rumor, relationship, and social concept can exist as data. The player controls one ordinary person inside that world, but the world does not revolve around the player. Non-player characters plan their own weeks, spend their own action economy, form relationships, travel, work, fail, succeed, remember, and affect society.

The design target is similar in spirit to Football Manager's data completeness, but applied to a whole social world instead of a sports league.

## 2. Core Principles

### 2.1 Data-Driven Simulation

The engine should contain no domain-specific simulation logic.

The engine may know how to:

- Store entities and components.
- Load definitions and mods.
- Validate schemas.
- Run queries.
- Resolve action schedules.
- Route events.
- Execute sandboxed scripts.
- Maintain indexes.
- Render grammar templates.
- Save and load world state.

The engine should not know what these concepts mean:

- Hunger.
- Crime.
- Romance.
- Magic.
- Law.
- Religion.
- Skill training.
- Faction loyalty.
- Marriage.
- Reputation.
- Social class.

Those are defined by data, configuration, and scripts.

### 2.2 The Core Game Is A Mod

The "core rules" should be packaged like a built-in mod.

The engine loads:

```text
Engine
  Generic execution layer.

Core Mod
  Defines people, weeks, actions, travel, needs, relationships, text, AI goals.

External Mods
  Add or patch components, actions, scripts, templates, factions, locations, rules.
```

This means another mod can change the action economy, replace weekly turns with monthly turns, add magic travel, rebalance social actions, or rewrite output text without changing engine source code.

### 2.3 Player Is Not The Center

The player controls one person in the world.

The player character is an entity like every other character. The only special difference is that the player's weekly plan is chosen by the player instead of by AI.

The world can change without the player:

- People can marry, die, travel, fight, work, gossip, and scheme.
- Factions can grow or collapse.
- Markets can shift.
- Rumors can spread.
- Crimes can happen out of sight.
- Distant regions can progress independently.

The simulation should support player-limited knowledge, but the underlying world state can still contain full data.

### 2.4 Everything Is An Entity

Physical and abstract things should use the same entity model.

Examples:

- Person.
- Room.
- Settlement.
- Region.
- Item.
- Family.
- Faction.
- Job.
- Project.
- Relationship.
- Rumor.
- Law.
- Disease.
- Debt.
- Scandal.
- Memory.
- Market.
- Religion.
- Treaty.
- Historical event.

This keeps the model flexible and moddable.

## 3. High-Level Architecture

```text
+------------------------+
|        Game UI         |
+-----------+------------+
            |
            v
+------------------------+
|   Player Input Layer   |
+-----------+------------+
            |
            v
+------------------------+
|   Action Affordances   |
+-----------+------------+
            |
            v
+------------------------+
| Weekly Plan Scheduler  |
+-----------+------------+
            |
            v
+------------------------+
|      ECS World         |
| Entities + Components  |
+-----------+------------+
            |
            v
+------------------------+
|   Command + Event Bus  |
+-----------+------------+
            |
            v
+------------------------+
| Wasm / Script Runtime  |
+-----------+------------+
            |
            v
+------------------------+
| Grammar Output System  |
+------------------------+
```

The engine is a deterministic execution layer. Data defines content and rules. Scripts define domain behavior. The UI queries possible actions from the world.

## 4. Entity Identity Model

The system should distinguish content identifiers from runtime identifiers.

### 4.1 DefName

`defName` is a stable content identifier from data files.

Examples:

```text
Actor_Bob
Zone_Tavern_PrancingPony
Faction_TownGuard
Action_SocialVisit
Rumor_BobStoleBread
```

Mods refer to `defName`.

### 4.2 EntityID

`EntityID` is a fast runtime numeric ID used internally by the ECS.

Example:

```text
1042
1043
1044
```

Systems should use integer IDs during simulation for performance.

### 4.3 InstanceID

`InstanceID` is an optional save-stable identifier for spawned or cloned runtime entities.

Examples:

```text
world-0001-person-000782
settlement-bree-rumor-0043
```

This is useful when multiple runtime entities come from the same definition.

### 4.4 Identity Summary

```text
DefName
  Design-time content ID.

EntityID
  Runtime numeric ECS ID.

InstanceID
  Save-stable runtime identity.
```

## 5. Definitions And Instances

### 5.1 Definition

A definition is a blueprint loaded from data.

```json
{
  "defName": "Actor_Wolf",
  "components": {
    "Description": {
      "name": "wolf",
      "definiteName": "the wolf",
      "indefiniteName": "a wolf",
      "pronouns": "it/it/its/its/itself",
      "adjectives": ["lean", "gray"]
    },
    "Needs": {
      "foodSecurity": 40,
      "health": 80,
      "stress": 10
    }
  }
}
```

### 5.2 Instance

An instance is a runtime entity created from a definition.

```json
{
  "entityID": 1842,
  "defName": "Actor_Wolf",
  "instanceID": "wolf-pack-3-member-7",
  "components": {
    "Location": {
      "parentID": 90
    },
    "Needs": {
      "foodSecurity": 22,
      "health": 76,
      "stress": 30
    }
  }
}
```

Definitions describe what something starts as. Instances describe what it currently is.

## 6. ECS Model

### 6.1 Entities

Entities are IDs with attached components.

The engine should not require entity inheritance at runtime. Inheritance is a definition loading feature.

### 6.2 Components

Components hold state. They should not contain behavior.

There are two broad component classes:

- Native engine components.
- Opaque mod components.

### 6.3 Systems

Systems process entities and components.

Core engine systems should be generic:

- Action scheduler.
- Event dispatcher.
- Location index updater.
- Query executor.
- Script invocation system.
- Save/load system.
- Text rendering system.

Domain-specific systems should be data or script-driven:

- Hunger decay.
- Crime handling.
- Romance.
- Skill training.
- Job markets.
- Travel risk.
- Rumor spread.

## 7. Component Storage

### 7.1 Native Engine Components

Native components are known by the engine and are strongly typed.

Examples:

```text
DefinitionRef
Location
Connections
Description
Tags
ScriptBinding
EventListener
Knowledge
Visibility
```

These components are native because the engine needs them for generic infrastructure.

### 7.2 Opaque Mod Components

Opaque components are arbitrary JSON values.

Examples:

```text
Needs
Skills
Traits
Ambitions
Personality
FactionMembership
LawProfile
CrimeRecord
MagicMana
EconomicRole
DiseaseState
RomanceState
```

The engine stores these components, validates them if schemas are available, indexes configured fields, and passes them to scripts.

The engine should not hardcode their meaning.

## 8. Component Registry

Every component should be registered, including opaque components.

Example:

```json
{
  "componentName": "Needs",
  "storage": "opaque",
  "schema": "Core/Schemas/Needs.schema.json",
  "indexedFields": ["foodSecurity", "health", "stress"],
  "scriptAccess": {
    "read": true,
    "write": true
  },
  "defaultValue": {
    "foodSecurity": 50,
    "health": 80,
    "stress": 20
  }
}
```

The registry tells the engine:

- The component exists.
- How to validate it.
- Whether scripts can read it.
- Whether scripts can write it.
- Which fields should be indexed.
- What default value to apply.

## 9. Mod Loading Pipeline

### 9.1 Load Order

Recommended load pipeline:

```text
1. Discover mods.
2. Read mod metadata.
3. Build dependency graph.
4. Sort by dependency and load priority.
5. Load component registries.
6. Load schemas.
7. Load base definitions.
8. Apply overwrites.
9. Resolve inheritance.
10. Apply patches.
11. Validate final definitions.
12. Compile action registry.
13. Compile grammar templates.
14. Compile indexes.
15. Instantiate starting world.
16. Run startup scripts.
```

### 9.2 Mod Metadata

```json
{
  "modID": "example.expanded_taverns",
  "name": "Expanded Taverns",
  "version": "1.2.0",
  "dependencies": ["core"],
  "loadAfter": ["core.social"],
  "loadBefore": ["example.city_overhaul"]
}
```

### 9.3 Inheritance

Inheritance copies a parent definition and overrides selected fields.

```json
{
  "defName": "Actor_Bob",
  "inherits": "Actor_BaseHuman",
  "components": {
    "Description": {
      "name": "Bob"
    }
  }
}
```

### 9.4 Overwrite

An overwrite replaces a definition with the same `defName`.

This should be allowed but reported clearly in mod conflict diagnostics.

### 9.5 Patch

Patch files modify definitions surgically.

```json
{
  "target": "Actor_Bob",
  "op": "replace",
  "path": "/components/Description/adjectives",
  "value": ["drunk", "loud", "scarred"]
}
```

Useful operations:

```text
add
remove
replace
merge
append
prepend
multiply
clamp
```

`merge` and `append` are especially useful for mods because they reduce conflicts.

## 10. Configuration System

All balance rules should live in data.

The engine should not hardcode:

- Default weekly action count.
- Travel costs.
- Action costs.
- Skill names.
- Location types.
- Relationship stats.
- Text templates.
- AI goals.
- Crime rules.
- Faction rules.

### 10.1 Turn Economy Config

```json
{
  "id": "core.weekly_action_economy",
  "tickLength": {
    "unit": "week",
    "amount": 1
  },
  "baseActionBudget": {
    "formula": "5 + trait_bonus - health_penalty - imprisonment_penalty"
  },
  "variables": {
    "trait_bonus": {
      "sumModifiersFromComponent": "ActionEconomyModifiers"
    },
    "health_penalty": {
      "table": "core.health_action_penalty"
    },
    "imprisonment_penalty": {
      "ifActorHasTag": "imprisoned",
      "value": 3,
      "else": 0
    }
  },
  "minActions": 0,
  "maxActions": 10
}
```

The default design is 5 weekly actions, but that must be configurable.

### 10.2 Simulation Phase Config

```json
{
  "id": "core.weekly_tick_phases",
  "phases": [
    "calendar",
    "world_pressure",
    "action_budget",
    "npc_planning",
    "player_plan_validation",
    "action_rounds",
    "event_reactions",
    "memory_updates",
    "rumor_spread",
    "project_updates",
    "narrative_output",
    "snapshot"
  ]
}
```

Mods can add, remove, or reorder phases if the engine supports phase extension.

## 11. Weekly Tick Model

The game advances in weekly ticks.

A tick is not a single moment. A tick is a resolved slice of society.

### 11.1 Weekly Tick Structure

Recommended phase order:

```text
1. Calendar Phase
2. World Pressure Phase
3. Action Budget Phase
4. NPC Planning Phase
5. Player Plan Phase
6. Action Resolution Rounds
7. Event Reaction Phase
8. Memory And Relationship Phase
9. Rumor And Knowledge Phase
10. Project Phase
11. Narrative Output Phase
12. Snapshot Phase
```

### 11.2 Calendar Phase

The world advances one week.

```json
{
  "Calendar": {
    "year": 1042,
    "season": "Autumn",
    "week": 37,
    "tags": ["harvest_season", "tax_due_soon"]
  }
}
```

Calendar tags can affect scripts and actions.

### 11.3 World Pressure Phase

This phase creates high-level pressures.

Examples:

- Food shortage.
- Festival week.
- Election season.
- War danger.
- Plague outbreak.
- Bad weather.
- Tax deadline.
- Religious holiday.

These pressures become events, tags, modifiers, or opportunities.

### 11.4 Action Budget Phase

Each character receives a weekly action budget from config.

Default target:

```text
5 meaningful actions per week.
```

Example:

```json
{
  "WeeklyActionBudget": {
    "base": 5,
    "bonus": 0,
    "penalty": 1,
    "final": 4,
    "reasons": ["Exhausted"]
  }
}
```

### 11.5 NPC Planning Phase

Autonomous characters create weekly plans using the same action system as the player.

### 11.6 Player Plan Phase

The player directly selects actions for the player character.

The player may select actions from menus attached to entities:

- Character menu.
- Location menu.
- Item menu.
- Faction menu.
- Rumor menu.
- Project menu.
- Job menu.
- Self menu.

### 11.7 Action Resolution Rounds

Actions should resolve in rounds instead of resolving one character's full week at once.

Example:

```text
Round 1:
  Alice works at the tavern.
  Bob searches for easy money.
  Guard Thomas patrols the market.
  Player trains swordsmanship.

Round 2:
  Bob steals from the tavern.
  Alice notices missing goods.
  Guard Thomas hears a complaint.
  Player visits a friend.

Round 3:
  Alice reports Bob.
  Bob tries to sell stolen goods.
  Guard Thomas opens an investigation.
  Player rests.
```

This gives characters a chance to react during the same week.

## 12. Action Economy

### 12.1 Default Budget

The default weekly budget is 5 actions.

This is a core mod rule, not an engine constant.

### 12.2 Action Costs

An action can cost:

- Weekly action points.
- Energy.
- Money.
- Social capital.
- Item durability.
- Health.
- Stress.
- Project resources.

Example:

```json
{
  "cost": {
    "weeklyActions": 1,
    "energy": 8,
    "money": 2
  }
}
```

### 12.3 Action Budget Modifiers

Possible modifiers:

- Illness.
- Injury.
- Imprisonment.
- Fatigue.
- Wealth.
- Servants.
- Social class.
- Transport access.
- Trait effects.
- Magic effects.
- Faction support.

Example:

```json
{
  "ActionEconomyModifiers": {
    "flatBonus": 1,
    "flatPenalty": 0,
    "tags": ["has_assistant"]
  }
}
```

## 13. Action Registry

Actions are data-defined.

The engine does not hardcode "Visit", "Work", "Train", or "Take a Walk".

### 13.1 Action Definition

```json
{
  "actionID": "core.social.visit",
  "displayName": "Visit",
  "category": "Social",
  "validTargetQuery": {
    "allComponents": ["Identity", "Location"]
  },
  "cost": {
    "weeklyActions": 1,
    "energy": 8
  },
  "travelPolicy": "allow_bundle",
  "requirements": [
    {
      "type": "known_to_actor"
    },
    {
      "type": "can_reach_this_week"
    }
  ],
  "effects": [
    {
      "type": "modify_relationship",
      "source": "actor",
      "target": "target",
      "field": "familiarity",
      "delta": 5
    },
    {
      "type": "emit_event",
      "eventType": "core.event.social_visit"
    }
  ],
  "aiScoring": {
    "baseWeight": 20,
    "modifiers": [
      {
        "ifRelationshipField": "affection",
        "multiplyBy": 0.4
      }
    ]
  }
}
```

### 13.2 Action Targets

Actions can target any entity.

Recommended initial target types:

```text
Self
Character
Location
Item
Faction
Project
Rumor
Relationship
Job
Event
Building
Family
```

### 13.3 Action Effects

Actions should produce commands and events instead of mutating state directly.

Possible effects:

- Modify component field.
- Add component.
- Remove component.
- Move entity.
- Create relationship.
- Modify relationship.
- Emit event.
- Spawn rumor.
- Advance project.
- Add memory.
- Add output request.
- Call script.

### 13.4 Scripted Effects

An action may call a Wasm script for complex logic.

```json
{
  "actionID": "core.crime.steal",
  "effectsScript": "Core/Scripts/actions/steal.wasm",
  "scriptPermissions": {
    "readComponents": ["Inventory", "Location", "Skills", "Traits"],
    "writeComponents": ["Inventory", "CrimeRecord"],
    "emitEvents": ["core.event.theft", "core.event.suspicion"]
  }
}
```

## 14. Affordance System

The affordance system determines what actions are available from an entity menu.

An affordance is an action made available because of:

- Actor state.
- Target state.
- Target components.
- Target tags.
- World state.
- Reachability.
- Player knowledge.
- Action requirements.

### 14.1 Menu Query Flow

```text
1. Player opens target entity menu.
2. Engine reads actor and target.
3. Action registry finds actions whose validTargetQuery matches.
4. Engine evaluates requirements.
5. Engine checks reachability and travel policy.
6. UI shows available actions.
7. UI may show locked actions with reasons.
```

### 14.2 NPC Menu Example

Opening `Actor_Alice` might show:

```text
Visit
Give Gift
Ask For Favor
Insult
Court
Threaten
Investigate
Hire
```

Locked examples:

```json
{
  "lockedActions": [
    {
      "actionID": "core.social.court",
      "reason": "Relationship too low"
    },
    {
      "actionID": "core.work.hire",
      "reason": "Alice is not available for hire"
    }
  ]
}
```

### 14.3 Location Menu Example

Opening `Zone_OldPark` might show:

```text
Take a Walk
Rest
Look For Rumors
Meet Locals
Train Athletics
Search Area
Sleep Rough
Commit Vandalism
```

### 14.4 Location Action Definition

```json
{
  "actionID": "core.location.take_walk",
  "displayName": "Take a Walk",
  "category": "Personal",
  "validTargetQuery": {
    "allComponents": ["LocationNode"],
    "hasTags": ["park"]
  },
  "cost": {
    "weeklyActions": 1,
    "energy": 4
  },
  "travelPolicy": "allow_free_local_only",
  "effects": [
    {
      "type": "modify_component_field",
      "entity": "actor",
      "component": "Needs",
      "field": "stress",
      "delta": -8
    },
    {
      "type": "emit_event",
      "eventType": "core.event.walked_in_park"
    }
  ]
}
```

## 15. Player Weekly Plan

The player directly selects actions for the player character.

Example:

```json
{
  "WeeklyPlan": {
    "actor": "PlayerCharacter",
    "week": 37,
    "actions": [
      {
        "slot": 1,
        "actionID": "core.work.shift",
        "target": "Zone_Tavern_PrancingPony"
      },
      {
        "slot": 2,
        "actionID": "core.social.visit",
        "target": "Actor_Alice"
      },
      {
        "slot": 3,
        "actionID": "core.skill.train",
        "target": "Skill_Swordsmanship"
      },
      {
        "slot": 4,
        "actionID": "core.location.take_walk",
        "target": "Zone_OldPark"
      },
      {
        "slot": 5,
        "actionID": "core.rumor.investigate",
        "target": "Rumor_DocksideSmuggling"
      }
    ]
  }
}
```

The player plan is not special to the engine. It uses the same `WeeklyPlan` structure as NPCs.

## 16. NPC Autonomy

### 16.1 NPCs Use The Same Actions

NPCs should not use a separate hidden action system.

An NPC weekly plan looks like this:

```json
{
  "WeeklyPlan": {
    "actor": "Actor_Bob",
    "week": 37,
    "actions": [
      {
        "slot": 1,
        "actionID": "core.work.odd_job",
        "target": "Zone_Docks"
      },
      {
        "slot": 2,
        "actionID": "core.social.drink",
        "target": "Zone_Tavern_PrancingPony"
      },
      {
        "slot": 3,
        "actionID": "core.crime.steal_food",
        "target": "Zone_Tavern_PrancingPony"
      }
    ]
  }
}
```

### 16.2 AI Goal State

NPCs choose plans based on goals.

```json
{
  "GoalState": {
    "activeGoals": [
      {
        "type": "EarnMoney",
        "urgency": 71
      },
      {
        "type": "ImproveRelationship",
        "target": "Actor_Alice",
        "urgency": 44
      },
      {
        "type": "AvoidGuard",
        "urgency": 62
      }
    ]
  }
}
```

### 16.3 AI Scoring

Actions expose AI scoring data.

```json
{
  "aiScoring": {
    "baseWeight": 30,
    "goalMatches": ["EarnMoney"],
    "modifiers": [
      {
        "ifActorTrait": "Impulsive",
        "add": 10
      },
      {
        "ifRiskHigh": true,
        "multiply": 0.5
      }
    ]
  }
}
```

The engine can evaluate generic scoring rules and call scripts for advanced planning.

## 17. Spatial Model

### 17.1 Container Paradigm

Space is represented through containment.

```rust
struct Location {
    parent_id: EntityID
}
```

Examples:

```text
Human inside Tavern
Sword inside Backpack
Backpack carried by Human
City inside Country
Country inside Region
Memory inside Mind
Rumor inside Tavern
```

Everything uses the same model.

### 17.2 Location Hierarchy

Example:

```text
Universe
  Region
    Settlement
      District
        Building
          Room
            Container
              Item
```

This should not require hardcoded world nesting. It is just `Location.parentID`.

### 17.3 Connections

Locations connect through graph edges.

```json
{
  "Connections": {
    "exits": {
      "Library": {
        "target": "Zone_Library"
      },
      "Train": {
        "target": "Zone_DowntownStation",
        "weeklyActions": 1
      }
    }
  }
}
```

If an exit defines `weeklyActions`, that explicit edge cost is used. If it omits `weeklyActions`, the travel system derives the edge cost from hierarchy rules.

### 17.4 Conditional Connections

```json
{
  "Connections": {
    "exits": {
      "Cellar": {
        "target": "Zone_TavernCellar",
        "conditions": [
          {
            "type": "door_unlocked",
            "door": "Door_TavernCellar"
          }
        ]
      }
    }
  }
}
```

Conditions are data-driven.

## 18. Travel System

Travel is data-defined.

### 18.1 Rule

Nearby travel is free. Long-distance travel consumes weekly action points.

This is not hardcoded. It comes from config.

### 18.2 Travel Scope

Hierarchy cost rules use a generic scope component. The engine only reads `level`; `scopeType` is descriptive data for modders and tools.

```json
{
  "TravelScope": {
    "level": 2,
    "scopeType": "city"
  }
}
```

Example seed hierarchy:

```text
World_Earth                      level 0
  Country_Fictional              level 1
    City_Northbridge             level 2
      LocalArea_NorthbridgeCampus level 3
        School_NorthbridgeHigh
          Zone_Homeroom1A
          Zone_Library
```

### 18.3 Travel Config

```json
{
  "id": "core.travel_rules",
  "graph": {
    "sameNodeWeeklyActions": 0,
    "defaultEdgeWeeklyActions": 1,
    "maxPathEdges": 8
  },
  "hierarchyRules": [
    {
      "sameLevel": 3,
      "weeklyActions": 0
    },
    {
      "differentLevel": 2,
      "weeklyActions": 1
    },
    {
      "differentLevel": 1,
      "weeklyActions": 2
    },
    {
      "differentLevel": 0,
      "weeklyActions": 4
    }
  ],
  "policies": {
    "allow_travel_cost": {
      "mode": "allowTravelCost"
    },
    "local_only": {
      "mode": "localOnly"
    },
    "no_travel_required": {
      "mode": "noTravelRequired"
    }
  }
}
```

Hierarchy rules are evaluated only after explicit edge `weeklyActions`. Route reachability still comes from `Connections.exits`.

### 18.4 Reachability Result

When checking a target, the engine can produce:

```json
{
  "actor": "PlayerCharacter",
  "target": "Actor_Elena",
  "reachability": {
    "canReachThisWeek": true,
    "travelActionCost": 2,
    "path": ["Zone_Homeroom1A", "Zone_Library"]
  }
}
```

### 18.5 Travel Policies

Actions define whether travel can be bundled.

```text
allow_travel_cost
local_only
no_travel_required
```

Examples:

```text
Visit in person
  allow_bundle

Send letter
  remote_allowed

Work at bakery
  must_be_local

Attend trial
  must_be_local_at_week_start

Investigate ruin
  travel_first_then_resolve
```

### 18.5 Bundled Travel

If Elena is 2 action points away and `Visit` costs 1 action, the UI can show:

```text
Travel and Visit Elena - 3 actions
```

### 18.6 Travel Side Effects

Travel can produce events.

```json
{
  "TravelEffect": {
    "energyCost": 20,
    "moneyCost": 8,
    "riskTags": ["road_bandits", "bad_weather"],
    "possibleEvents": ["travel_delay", "meet_traveler", "injury_on_road"]
  }
}
```

## 19. Late Validation

Actions should be validated twice.

```text
Planning validation
  Can this action be selected right now?

Resolution validation
  Is this action still possible when it resolves?
```

Example:

```text
The player plans to visit Alice.
Alice leaves town before the action resolves.
The visit may fail, refund, reschedule, or become a search action.
```

Action definitions specify failure behavior.

```json
{
  "onInvalidAtResolution": "refund",
  "failureTemplate": "core.text.action.target_missing"
}
```

Possible behaviors:

```text
refund
fail_and_consume
replace_with_fallback
reschedule
ask_player_next_week
```

## 20. Command Buffer

Scripts and actions should not directly mutate the world during execution.

They should emit commands.

### 20.1 Command Examples

```text
SpawnEntity
DespawnEntity
SetComponent
SetComponentField
AddComponent
RemoveComponent
MoveEntity
EmitEvent
ScheduleEvent
AttachTag
RemoveTag
CreateRelationship
ModifyRelationship
WriteMemory
AdvanceProject
AddOutputRequest
```

### 20.2 Command Structure

```json
{
  "commands": [
    {
      "type": "SetComponentField",
      "entity": "actor",
      "component": "Needs",
      "field": "stress",
      "value": 35
    },
    {
      "type": "EmitEvent",
      "event": {
        "type": "core.event.social_visit",
        "source": "actor",
        "target": "target",
        "tags": ["social", "private"]
      }
    }
  ]
}
```

Command buffering improves:

- Determinism.
- Debugging.
- Replay.
- Conflict handling.
- Mod safety.

## 21. Event Bus

Events are first-class entities or records.

### 21.1 Event Structure

```json
{
  "eventID": 90012,
  "type": "core.event.assault",
  "source": 1042,
  "target": 1043,
  "location": 502,
  "tick": 14822,
  "tags": ["violence", "crime", "public"],
  "payload": {
    "damageIntent": "minor",
    "weapon": 2102
  }
}
```

### 21.2 Event Rules

Events should include:

- Type.
- Source.
- Target.
- Location.
- Tick.
- Tags.
- Payload.
- Visibility rules.
- Importance score.

### 21.3 Event Ordering

Ordering must be deterministic.

Recommended ordering keys:

```text
tick
phase
round
action_slot
actor_id
event_sequence
```

### 21.4 Event Loop Protection

Because events can trigger reactions, the engine needs limits:

- Max event depth.
- Max events per tick.
- Max commands per script.
- Max script execution time.

## 22. Reactions

Reactions are consequences of events.

### 22.1 Free Reactions

Free reactions do not consume weekly action points.

Examples:

- Notice event.
- Gain memory.
- Change opinion.
- Feel fear.
- Become suspicious.

### 22.2 Costly Reactions

Costly reactions consume action economy or create future plans.

Examples:

- Investigate.
- Retaliate.
- Travel to confront someone.
- Report a crime.
- Protect someone.
- Spread a rumor.

Example:

```text
Alice sees Bob steal bread.

Free reaction:
  Alice remembers Bob stole from her.

Costly reaction:
  Alice spends 1 action reporting Bob to the guard.
```

## 23. Perception And Knowledge

The player should not automatically know everything.

The world can store full truth, while the player UI only shows what the player character knows, suspects, or hears as rumor.

### 23.1 Perception Component

```json
{
  "Perception": {
    "hearingRange": 1,
    "visionBlockedByContainers": true,
    "canPerceiveTags": ["public", "spoken", "violence"],
    "ignoredTags": ["private", "internal"]
  }
}
```

### 23.2 Knowledge States

Recommended knowledge levels:

```text
unknown
rumored
suspected
observed
confirmed
omniscient_debug
```

### 23.3 Knowledge-Aware UI

Example:

World truth:

```text
Alice secretly met the crime boss at the docks.
```

Player-visible knowledge:

```text
Alice was seen near the docks late in the week.
```

## 24. Relationship Graph

Relationships should be independent entities.

### 24.1 Relationship Component

```json
{
  "Relationship": {
    "sourceID": "Actor_Bob",
    "targetID": "Actor_Alice",
    "trust": 40,
    "fear": 5,
    "respect": 20,
    "affection": 60,
    "resentment": 0,
    "tags": ["Friend"]
  }
}
```

### 24.2 Why Relationships Are Entities

This allows:

- Asymmetric relationships.
- Relationships with factions.
- Relationships with places.
- Relationships with objects.
- Relationships with rumors.
- Relationships with concepts.
- Relationship history.
- Relationship-specific memories.

Examples:

```text
Bob loves Alice, but Alice fears Bob.
The guard distrusts Bob.
Bob hates the town council.
Alice loves the old tavern.
The church despises a heresy.
The player fears a specific sword.
```

### 24.3 Relationship Memory

```json
{
  "MemoryLog": {
    "memories": [
      {
        "eventType": "core.event.gift_given",
        "tick": 1200,
        "weight": 12
      }
    ]
  }
}
```

## 25. Character Data Model

Every person should have full profile data, even if they are simulated at different detail levels.

Example:

```json
{
  "components": {
    "Identity": {
      "name": "Bob",
      "age": 34,
      "culture": "Breefolk",
      "socialClass": "Laborer"
    },
    "Description": {
      "name": "Bob",
      "pronouns": "he/him/his/his/himself",
      "adjectives": ["drunk", "loud"]
    },
    "Traits": {
      "values": ["Impulsive", "Sociable", "Resentful"]
    },
    "Skills": {
      "labor": 42,
      "brawling": 31,
      "persuasion": 18,
      "stealth": 24
    },
    "Needs": {
      "foodSecurity": 38,
      "money": 12,
      "health": 71,
      "stress": 49
    },
    "Ambitions": {
      "primary": "GainWealth",
      "secondary": ["AvoidShame", "FindCompanionship"]
    },
    "Reputation": {
      "local": 22,
      "criminalSuspicion": 15
    }
  }
}
```

### 25.1 FM-Style Person UI

The player should be able to inspect people like a database.

Suggested tabs:

- Profile.
- Stats.
- Traits.
- Skills.
- Relationships.
- Family.
- Faction.
- Job.
- Wealth.
- Health.
- History.
- Recent events.
- Known rumors.
- Projects.
- Reputation.

The visible information should respect player knowledge unless debug mode is enabled.

## 26. Simulation Detail Tiers

Every person can have full data, but not every person needs the same simulation cost every week.

This is not player-centered. It is world-performance centered.

### 26.1 Detail Levels

```text
Detail 3
  Full action planning and rich event processing.
  Used for major characters, active conflicts, local drama, leaders, player area.

Detail 2
  Normal named-person simulation.
  Uses simplified planning and fewer event checks.

Detail 1
  Distant named-person simulation.
  Updates job, health, relationships, and projects in aggregate.

Detail 0
  Frozen or statistical update only.
```

### 26.2 Dynamic Detail Escalation

Regions or people can increase simulation detail because of world events, not because of the player.

Examples:

- Civil war begins in a distant region.
- A plague reaches a city.
- A faction leader is assassinated.
- A major election begins.
- A famous trial happens.
- A trade crisis affects the whole region.

## 27. Population Groups

Background populations can be represented as group entities.

```json
{
  "PopulationGroup": {
    "groupType": "UrbanLaborers",
    "count": 240,
    "wealth": 32,
    "unrest": 18,
    "health": 72,
    "loyaltyToRuler": 44
  }
}
```

Population groups can interact with named characters and factions.

Examples:

- A faction recruits from laborers.
- Bread prices increase unrest.
- A priest improves morale.
- Disease lowers health.
- Riots spawn named events.

## 28. Society Entities

A society simulator needs abstract entities.

Examples:

```text
Faction
Family
Guild
Law
Rumor
Disease
Market
Religion
War
Treaty
Debt
Scandal
Custom
Public Mood
```

### 28.1 Rumor Example

```json
{
  "defName": "Rumor_BobStoleFromAlice",
  "components": {
    "Description": {
      "name": "the rumor that Bob stole from Alice",
      "definiteName": "the rumor about Bob stealing from Alice",
      "indefiniteName": "a rumor about Bob stealing from Alice",
      "pronouns": "it/it/its/its/itself"
    },
    "Rumor": {
      "truthValue": 0.8,
      "spread": 12,
      "knownByFactions": ["Faction_TavernRegulars"],
      "tags": ["crime", "local", "reputation"]
    },
    "Location": {
      "parentID": "Zone_Tavern_PrancingPony"
    }
  }
}
```

## 29. Projects

Projects represent long-running efforts.

```json
{
  "Project": {
    "name": "Repair the Old Bridge",
    "owner": "Faction_TownCouncil",
    "location": "Zone_NorthRoad",
    "progress": 42,
    "requiredProgress": 100,
    "weeklyProgress": 8,
    "requiredResources": {
      "wood": 40,
      "labor": 12
    },
    "tags": ["infrastructure", "public"]
  }
}
```

Possible projects:

- Build a house.
- Raise an army.
- Write a book.
- Recover from injury.
- Train a skill.
- Court a spouse.
- Investigate a crime.
- Start a rebellion.
- Spread a religion.
- Build a business.

Projects can be action targets.

## 30. Storylets

Storylets are data-defined narrative opportunities.

They are useful for social drama and authored situations without hardcoding.

### 30.1 Storylet Definition

```json
{
  "storyletID": "core.tavern.theft_accusation",
  "conditions": [
    {
      "component": "Relationship",
      "source": "victim",
      "target": "accused",
      "field": "trust",
      "lessThan": 20
    },
    {
      "locationHasTag": "tavern"
    }
  ],
  "weight": 30,
  "cooldownWeeks": 12,
  "effects": [
    {
      "type": "ModifyRelationship",
      "source": "victim",
      "target": "accused",
      "field": "trust",
      "delta": -15
    },
    {
      "type": "EmitEvent",
      "eventType": "core.event.theft_accusation"
    }
  ]
}
```

### 30.2 Storylet Uses

Storylets can handle:

- Social encounters.
- Accusations.
- Marriage proposals.
- Betrayals.
- Public scandals.
- Local festivals.
- Faction disputes.
- Religious events.
- Job offers.
- Illness complications.

## 31. Script Runtime

Game logic should be executed through sandboxed scripts, preferably WebAssembly.

### 31.1 Wasm Runtime

The engine embeds a Wasm runtime such as Wasmtime.

Modders can write logic in any language that compiles to Wasm, depending on supported ABI.

### 31.2 Script Host API

Scripts should use a small host API.

Examples:

```text
get_component(entity, component)
set_component(entity, component, value)
query_entities(filter)
emit_event(event)
get_relationship(source, target)
random_float(scope)
log(level, message)
add_output(templateID, bindings)
```

### 31.3 Capabilities

Scripts should declare permissions.

```json
{
  "script": "logic/patron.wasm",
  "permissions": {
    "readComponents": ["Needs", "Relationship", "Location"],
    "writeComponents": ["Needs", "AIState"],
    "emitEvents": ["core.event.speech", "core.event.move_intent"],
    "queries": ["same_location", "relationships_from_self"]
  }
}
```

### 31.4 Script Limits

Scripts need sandbox limits:

- Execution time.
- Memory.
- Command count.
- Query count.
- Recursion/event depth.
- Log volume.

## 32. Query System

The engine should provide structured queries.

### 32.1 Query Example

```json
{
  "all": ["Location", "Description"],
  "where": {
    "Location.parentID": 502
  }
}
```

### 32.2 Important Indexes

```text
ComponentName -> EntityIDs
ParentID -> Child EntityIDs
DefName -> EntityIDs
InstanceID -> EntityID
Tag -> EntityIDs
Relationship.SourceID -> Relationship EntityIDs
Relationship.TargetID -> Relationship EntityIDs
EventType -> Listener Scripts
Event.Location -> Observers
FactionID -> Members
LocationNode -> Graph Edges
```

Indexes should usually be rebuilt on load, not saved.

## 33. Text And Grammar System

Text is generated from structured events and grammar templates.

Actions and scripts should not print final prose directly.

### 33.1 Output Flow

```text
Action resolves
  -> emits event
  -> event creates output request
  -> grammar system selects template variant
  -> entity grammar is resolved
  -> player knowledge filter is applied
  -> final text is produced
```

### 33.2 Output Request

```json
{
  "templateID": "core.text.social_visit",
  "bindings": {
    "actor": "Actor_Player",
    "target": "Actor_Alice",
    "location": "Zone_OldPark"
  },
  "audience": "player"
}
```

### 33.3 Template With Variations

```json
{
  "templateID": "core.text.social_visit",
  "variationPolicy": {
    "avoidRepeatingSameTemplateForWeeks": 4,
    "avoidRepeatingSameVariantForWeeks": 8,
    "fallbackIfAllBlocked": true
  },
  "variants": [
    {
      "variantID": "social_visit_01",
      "weight": 50,
      "text": "{actor.name} spent time with {target.name} at {location.name}."
    },
    {
      "variantID": "social_visit_02",
      "weight": 30,
      "text": "{actor.name} visited {target.name} near {location.definiteName}."
    },
    {
      "variantID": "social_visit_03",
      "weight": 20,
      "text": "{actor.name} and {target.name} talked for a while at {location.name}."
    }
  ]
}
```

### 33.4 Description Component

Entities should expose grammar-friendly names.

```json
{
  "Description": {
    "name": "old park",
    "shortName": "park",
    "definiteName": "the old park",
    "indefiniteName": "an old park",
    "pronouns": "it/it/its/its/itself",
    "adjectives": ["quiet", "overgrown"]
  }
}
```

For a person:

```json
{
  "Description": {
    "name": "Alice",
    "shortName": "Alice",
    "definiteName": "Alice",
    "indefiniteName": "Alice",
    "pronouns": "she/her/her/hers/herself",
    "adjectives": ["sharp-eyed", "reserved"]
  }
}
```

### 33.5 Pronoun Fields

The grammar system should expose:

```text
subject
object
possessiveAdjective
possessivePronoun
reflexive
```

Example:

```json
{
  "text": "{actor.name} lost {actor.pronoun.possessiveAdjective} temper with {target.name}."
}
```

Output:

```text
Bob lost his temper with Alice.
```

### 33.6 Grammar Functions

Useful template functions:

```text
{name:actor}
{definite:location}
{indefinite:item}
{article:item}
{pronoun:actor:subject}
{pronoun:actor:possessiveAdjective}
{possessive:actor}
{plural:item}
{capitalize:...}
```

### 33.7 Conditional Variants

```json
{
  "templateID": "core.text.relationship_improved",
  "variants": [
    {
      "variantID": "close_friendship",
      "weight": 40,
      "conditions": [
        {
          "relationshipField": "affection",
          "greaterThan": 60
        }
      ],
      "text": "{actor.name} grew closer to {target.name}."
    },
    {
      "variantID": "low_trust",
      "weight": 30,
      "conditions": [
        {
          "relationshipField": "trust",
          "lessThan": 20
        }
      ],
      "text": "{actor.name} found {target.name} a little less difficult to trust."
    },
    {
      "variantID": "generic",
      "weight": 20,
      "text": "{actor.name}'s opinion of {target.name} improved."
    }
  ]
}
```

### 33.8 Style Tags

Templates can support styles.

```json
{
  "templateID": "core.text.theft_accusation",
  "variants": [
    {
      "style": ["plain"],
      "text": "{accuser.name} accused {accused.name} of stealing from {location.definiteName}."
    },
    {
      "style": ["chronicle"],
      "text": "Word spread that {accuser.name} had accused {accused.name} of theft at {location.definiteName}."
    },
    {
      "style": ["gossip"],
      "text": "People whispered that {accused.name} had sticky fingers around {accuser.name}'s things."
    }
  ]
}
```

### 33.9 Knowledge-Aware Templates

```json
{
  "templateID": "core.text.secret_meeting",
  "variants": [
    {
      "knowledge": "full",
      "text": "{actor.name} secretly met {target.name} at {location.definiteName}."
    },
    {
      "knowledge": "partial",
      "text": "{actor.name} was seen near {location.definiteName}."
    },
    {
      "knowledge": "rumor",
      "text": "Rumors placed {actor.name} near {location.definiteName}."
    }
  ]
}
```

### 33.10 Modded Writing

Mods can patch text variants.

```json
{
  "op": "append",
  "target": "core.text.social_visit",
  "path": "/variants",
  "value": {
    "variantID": "mod_quiet_conversation",
    "weight": 10,
    "text": "{actor.name} shared a quiet conversation with {target.name}."
  }
}
```

This allows writing mods, localization mods, and tone packs.

## 34. Weekly Chronicle

At the end of a week, the game generates a visible report for the player.

The report should be based on player knowledge, not omniscient truth.

### 34.1 Chronicle Example

```text
Week 37, Autumn, Year 1042

Rain spoiled part of the harvest outside town.
At the Prancing Pony, Alice accused Bob of stealing food.
The town guard opened an investigation.
Bread prices rose again, and laborer unrest increased slightly.
```

### 34.2 Importance Scoring

Not every event deserves prose.

```json
{
  "EventImportance": {
    "baseScore": 20,
    "modifiers": [
      {
        "ifTag": "death",
        "add": 80
      },
      {
        "ifInvolvesPlayerKnownEntity": true,
        "add": 40
      },
      {
        "ifPublic": true,
        "add": 15
      }
    ]
  }
}
```

Output tiers:

```text
Major event
  Full paragraph or scene.

Medium event
  One sentence in weekly report.

Minor event
  Stored silently as memory or history.
```

## 35. Save System

The save stores runtime state.

### 35.1 Save Structure

```json
{
  "saveVersion": 12,
  "engineVersion": "0.4.0",
  "activeMods": [
    {
      "modID": "core",
      "version": "0.4.0"
    }
  ],
  "tick": 48122,
  "calendar": {
    "year": 1042,
    "week": 37
  },
  "entities": [],
  "eventQueue": [],
  "rngState": {},
  "recentTextMemory": {},
  "indexes": "rebuilt_on_load"
}
```

### 35.2 Save Migration

Definitions and saves need versions.

```json
{
  "defName": "Actor_Bob",
  "version": 3,
  "migrations": [
    "bob_v1_to_v2.wasm",
    "bob_v2_to_v3.wasm"
  ]
}
```

The engine should report missing migration paths clearly.

## 36. Determinism

Determinism is important for debugging and replay.

Rules:

- Stable entity iteration order.
- Seeded random number generation.
- Fixed tick phases.
- Command buffers.
- Deterministic event ordering.
- No uncontrolled wall-clock time in scripts.
- Deterministic action conflict resolution.

### 36.1 Random Number Generation

Use scoped RNG streams.

Examples:

```text
world.weather
actor.1042.planning
event.90012.outcome
text.weekly_chronicle
```

Scoped RNG makes simulation less fragile when unrelated systems change.

## 37. Debugging And Mod Tools

A moddable simulator needs strong introspection.

Recommended tools:

- Entity inspector.
- Component viewer.
- Action affordance debugger.
- Weekly plan viewer.
- Event log.
- Command buffer log.
- Script execution log.
- Relationship graph viewer.
- Location tree viewer.
- Query console.
- Mod conflict report.
- Patch preview.
- Save diff viewer.
- Grammar template preview.
- Player knowledge debugger.

### 37.1 Mod Conflict Report

Example:

```text
Actor_Bob modified by:
1. core/Defs/actors.json
2. tavern_expansion/Defs/bob_patch.json
3. crime_overhaul/Defs/bob_patch.json

Conflict:
Both mods replaced /components/AI/behaviorTree
```

## 38. Suggested Project Structure

```text
/Game
  /Core
    /Config
      turn_economy.json
      travel_rules.json
      simulation_phases.json
    /Components
    /Schemas
    /Defs
    /Actions
    /Scripts
    /Templates
    /Storylets
  /Mods
    /ExpandedTaverns
      mod.json
      /Config
      /Components
      /Schemas
      /Defs
      /Actions
      /Scripts
      /Templates
      /Storylets
      /Patches
  /Saves
  /Logs
```

Engine-side source structure should use Rust for the simulation core. The later display layer should use Tauri, but the core simulation should remain UI-independent.

Core modules should roughly map to:

```text
ecs
defs
mods
schemas
actions
turns
events
commands
queries
scripts
grammar
saves
debug
```

## 39. First Prototype Scope

The first prototype should prove the architecture without trying to build the whole world.

### 39.1 World Content

```text
One high school.
One playable grade.
20 named students.
4 staff members.
6 locations.
4 clubs or social groups.
5 subjects.
One exam-period pressure.
One social stat set: trust, familiarity, affection, rivalry, respect.
One student reputation model.
One stress/energy model.
One rumor system.
One weekly chronicle.
```

Suggested locations:

```text
Homeroom
Classroom Wing
Cafeteria
Library
Courtyard
Sports Field
```

Suggested groups:

```text
Student Council
Literature Club
Sports Club
Study Group
```

### 39.2 Required Systems

```text
Entity/component storage.
Definition loader.
Component registry.
Mod patching.
Location containment.
Connection graph.
Travel cost calculation.
Action registry.
Affordance menu query.
Five-action weekly player plan.
NPC weekly planning.
Round-based action resolution.
Command buffer.
Event bus.
Relationship entities.
Grammar template rendering.
Save/load.
```

### 39.3 Prototype Scenario

```text
The player is a student at Northbridge High.
Aki is a classmate with a fragile friendship with the player.
Kenji is involved in a rumor after an argument in the courtyard.
Mina is trying to improve her exam scores.
The Literature Club is preparing a spring anthology.
The player chooses five weekly actions.

During the week:
Students study, attend clubs, socialize, rest, and pursue goals.
The player may study, hang out with Aki, attend a club, investigate a rumor, or rest.
NPCs choose their own weekly plans.
The rumor about Kenji spreads or weakens depending on actions.
Relationships shift between classmates.
Academic stats and stress change.
The player hears only what their character plausibly learns.
The weekly chronicle summarizes the visible results.
```

This proves:

- NPC autonomy.
- Player as one person.
- Action economy.
- Targeted actions.
- Travel rules.
- Event ripples.
- Relationship changes.
- Rumor and knowledge filtering.
- Text variation.
- Mod-driven rules.

## 40. Key Design Decisions So Far

Current decisions:

- MVP setting is high school.
- Core simulation language is Rust.
- Future display layer is Tauri.
- First runnable interface should be a CLI runner.
- Turn scale is weekly.
- Default weekly action count is 5.
- Action count is configurable by mods.
- Player directly chooses actions.
- NPCs autonomously choose actions.
- Any entity can expose target actions.
- Nearby travel is free.
- Long-distance travel consumes action points.
- Travel rules are configurable by mods.
- Text uses a grammar system.
- Text supports variations.
- The player controls one person.
- The player is not the center of the world.
- Every person should have rich data like a management sim.

## 41. Open Design Questions

These are not blockers, but they should be decided before implementation gets far.

1. Should scripts be only Wasm, or should embedded scripting also be supported?
2. Should all entities be stored in one ECS world, or should distant regions be sharded?
3. Should action resolution be fully simultaneous by round, or initiative-based within each round?
4. Should failed player actions refund action points by default?
5. How strict should player knowledge filtering be?
6. Should the player have access to an optional omniscient debug/database mode?
7. Should the grammar system target only English first, or be designed for localization from day one?
8. How large should the first playable school be?
9. How much UI should exist before the simulation prototype is considered successful?
10. How much school schedule detail should exist, such as fixed classes, exams, clubs, weekends, and holidays?

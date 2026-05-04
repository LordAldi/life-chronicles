# Modding Goals

Goals are player-facing hooks. Existing goals that only define `suggestedActions` still load, but new bundled and modded goals should prefer explicit `recommendedActions` so the UI can explain why a move matters.

## Deadlines

Deadlines use week numbers:

```json
"deadline": {
  "dueWeek": 2,
  "label": "Due Week 2",
  "warningWeeks": 1
}
```

The engine derives `open`, `dueSoon`, `dueNow`, `overdue`, `failed`, and `complete` states from the current week, completion knowledge, and saved runtime state.

## Recommended Actions

```json
"recommendedActions": [
  {
    "actionID": "core.rumor.listen_for_tryout_rumor",
    "targetDefName": "Zone_SportsField",
    "reason": "The field is where the tryout details are most likely to surface.",
    "priority": 100
  }
]
```

If `recommendedActions` is empty, the engine falls back to `suggestedActions` crossed with `relatedEntities`.

## Immediate Consequence

```json
"deadlineConsequence": {
  "summary": "If the argument is ignored, the rumor gets louder.",
  "timing": { "mode": "immediate" },
  "primaryEntity": "Actor_Kenji",
  "effects": [
    {
      "type": "modifyRelationshipField",
      "source": "actor",
      "target": "target",
      "field": "trust",
      "delta": -3,
      "createIfMissing": true
    }
  ]
}
```

Use `primaryEntity` whenever an effect refers to `target`. Consequence effects can use `modifyComponentField`, `modifyRelationshipField`, `emitEvent`, and `createOutputRequest`.

## Delayed Consequence

```json
"deadlineConsequence": {
  "summary": "The opportunity cools off if you wait too long.",
  "timing": { "mode": "delayed", "delayWeeks": 1 },
  "primaryEntity": "Club_StudyGroup",
  "effects": [
    {
      "type": "modifyComponentField",
      "entity": "Actor_Player",
      "component": "StudentState",
      "field": "stress",
      "delta": 2
    }
  ]
}
```

Delayed fallout marks the goal overdue at the deadline, then applies once at `dueWeek + delayWeeks`.

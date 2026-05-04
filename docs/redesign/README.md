# Life Chronicle Redesign

## Purpose

This folder is the source of truth for the Life Chronicle redesign. The redesign keeps the existing simulation loop intact, but rebuilds the player-facing experience around a game-first life RPG interface.

The core product direction is:

- life-stage neutral structure, with high school as the first skin
- game UI on top, simulation depth underneath
- screen-level read models instead of generic entity blobs
- Today loop first, then activity planning, entity pages, and story review
- debug inspection retained separately from normal player surfaces

## Design Philosophy

The game should feel like living through a character's life, not operating a database. Each turn should move through a clear rhythm:

```text
Scene -> Choice -> Cost -> Consequence -> New Context
```

The player should usually know:

- where they are in life
- what is happening now
- what they can do next
- what each choice costs or risks
- what changed after a choice
- which people, places, rumors, and goals are worth inspecting

The simulation can stay deep, but the first screen should read as a playable moment.

## Navigation Model

Primary navigation:

- **Today**: current life moment, resources, immediate choices, recent outcomes
- **Me**: player condition, traits, knowledge, goals, and personal history
- **People**: relationships and social circles
- **Map**: places, institutions, routes, and local activities
- **Plan**: weekly or future commitments
- **Story**: outcomes, rumors, memories, and recap feed
- **Options**: save/load, debug, accessibility, and settings

High-school labels can appear inside screen content, but the navigation should remain usable for later life stages such as college, work, family, and retirement.

## Success Criteria

The redesigned first playable slice is successful when:

- the player starts on Today and sees a playable scene, not a dashboard
- routine choices can be made from game-like action cards
- costs and likely outcomes are visible before committing
- consequences appear as short narrative and change chips
- people, places, rumors, and goals are clickable from story text
- entity pages are useful and emotional, not raw component dumps
- normal player screens hide raw component names, def names, and JSON fields
- each route screen can fetch and render its own read model

## Source Documents

- [Player Experience](player_experience.md)
- [Read Models](read_models.md)
- [UI System](ui_system.md)
- [Implementation Roadmap](implementation_roadmap.md)


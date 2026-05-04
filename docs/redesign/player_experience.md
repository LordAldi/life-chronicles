# Player Experience

## Core Loop

The player experience should prioritize a fast, readable loop:

```text
Read a life scene
Choose a response or activity
Preview costs and likely outcomes
Commit
See a short result
Inspect any linked context
Continue
```

The current weekly planning system remains valid, but the UI should frame planning as spending meaningful life moments rather than filling an administrative schedule.

## Today

Today is the first screen and the center of play.

It should show:

- current actor, life stage, week or day, and location
- compact resources such as energy, stress, money, health, or mood when available
- one short scene or situation
- clickable entity links in the scene
- two to four immediate choice cards
- recent change chips after a result
- suggested activities that can open the Activity Board

Today should avoid:

- registry counts
- raw component labels
- world debug totals
- save path controls
- long recap tables

High-school first skin example:

```text
Today at Northbridge
Week 1 / Homeroom 1-A / Energy 62 / Stress 24

The courtyard is still buzzing about Kenji's argument. Aki is in the library,
and the next math class is starting to matter.

[Look for rumors] [Study math] [Hang out with Aki] [Rest]
```

## Activity Board

The Activity Board replaces a generic action menu with a game-like choice space.

It should group actions by player intent:

- social
- study or work
- rest and health
- explore
- story hooks
- errands or life admin

Each action card should include:

- title
- short player-facing description
- target
- cost preview
- likely benefit or risk
- locked reason when unavailable
- whether it is already planned

The Activity Board can still call the engine for validation. The frontend stores only action and target picks.

## Entity Pages

Every meaningful entity should be inspectable, but entity pages should feel like RPG pages.

### Person Page

Shows:

- name, role, current location, and status line
- relationship summary from the player's perspective
- mood or current situation when known
- known facts, preferences, and social context
- memories or recent story mentions
- available actions
- related people, places, groups, rumors, or goals

### Place Page

Shows:

- name, vibe, and parent area
- who is here or often connected to it
- available activities
- local bonuses, hooks, rumors, or constraints
- connected places

### Rumor Page

Shows:

- known summary
- heat, credibility, or spread level when known
- related subject and location
- who knows or may know it when available
- actions that investigate, share, confront, or ignore it
- recent spread/outcome notes

### Generic Page

Shows:

- short header
- player-facing summary
- relevant links
- available actions

Generic pages must not fall back to raw JSON in normal play.

## Story And Outcomes

Story should answer:

- what happened?
- who was involved?
- what changed?
- what can I do next?

Resolved weeks should first show:

- a short headline
- narrative result lines
- consequence chips
- discovered entities or knowledge
- next suggestions

Detailed round logs, raw events, and debug payloads belong behind Options or a debug toggle.

## Desktop And Mobile

Desktop layout:

- left or top navigation
- central screen content
- optional contextual side panel only when it improves decisions

Mobile layout:

- top resource/status strip
- main content
- bottom navigation
- slide-up drawers for choices, entity links, and debug details

The normal play surface should be readable without opening multiple panels.


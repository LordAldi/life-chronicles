# UI System

## Visual Direction

The redesign should feel like a playable life RPG with management depth underneath.

Use:

- readable text-first layouts
- game-like action cards
- soft paper or journal surfaces
- restrained color accents
- clear resource chips
- short narrative blocks
- entity links that feel discoverable

Avoid:

- admin dashboards
- raw tables as the primary surface
- registry totals on the home screen
- visible JSON, component names, or opaque IDs in normal play
- oversized marketing-style pages

## Tone

Copy should be player-facing and natural.

Prefer:

- Today
- What now?
- People
- Map
- Story
- Known
- Locked
- You learned
- Kenji trusts you more

Avoid in normal play:

- entity
- component
- payload
- target query
- sourceID
- runtime
- registry

These terms are allowed only in debug surfaces.

## Layout Rules

### Today

Today should have:

- compact status strip
- scene card
- choice cards
- recent changes
- suggested next actions

It should not use a two-column dashboard unless there is a strong gameplay reason.

### Activity Board

Use category tabs or an activity map layout. Actions are cards with clear costs and outcomes. Suggested actions appear first.

### Entity Page

Use a header plus readable sections. Each entity type can use the same shell, but the body content must be type-specific.

### Story

Use feed cards. Each card should prioritize narrative and consequence chips before detailed logs.

## Component Inventory

### Status Strip

Shows clock, location, and resources. It should be compact and persistent where helpful.

### Scene Card

Shows a short title, one to three body paragraphs, and linked people/places/rumors/goals.

### Action Card

Shows:

- title
- target
- cost
- likely outcome or risk
- available/locked state
- planned count when relevant

### Entity Header

Shows:

- title
- subtitle or role
- status line
- current location
- tags

### Relationship Meter

Shows important relationship fields with game language. Example:

```text
Trust 12 / Familiarity 18 / Respect 4
```

If the relationship is low-detail, show a plain label instead of pretending precision.

### Change Chip

Shows consequences in compact form:

```text
Energy -5
Kenji familiarity +2
Math +4
Rumor heat +1
```

Use tone and wording, not color alone.

### Debug Drawer

Optional developer-only surface for raw components, full IDs, payloads, and old entity inspection views.

## Feedback Patterns

Before action:

- show cost and likely outcome on the card
- show locked reason inline

After action or week resolve:

- show a short headline
- show one or two narrative paragraphs
- show change chips
- link important entities
- offer next suggestions

Long text:

- split into short paragraphs
- use titles
- put deep logs behind details
- keep choices visually separated

## Responsive Behavior

Desktop:

- navigation may be side or top
- main content should remain readable at normal desktop widths
- optional side panels must not dominate the screen

Mobile:

- bottom navigation
- compact status strip
- action cards in a vertical stack
- entity details can use drawers or full-page routes


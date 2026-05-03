# Life Chronicle Design System

## Direction

The interface should feel like a personal chronicle of a life, with the high-school MVP using a school-life skin. It should avoid the feel of a work dashboard, CRM, or admin panel.

The UI should be calm, text-first, and readable. It can be dense, but it should feel like records, pages, choices, notes, and consequences.

## Design Principles

- **Life-stage neutral structure**: navigation should work for high school, adulthood, family, work, and later life.
- **Thematic skinning**: high-school visuals can use planner and campus language without trapping the whole app in school metaphors.
- **Consequences first**: resolved weeks should foreground readable story text and meaningful changes.
- **Data stays authored**: UI labels and groupings should come from API views, tags, components, and display names where possible.
- **Known-only by default**: player-facing views should respect actor knowledge filtering.
- **Debug is separate**: raw JSON and omniscient views should be opt-in developer affordances.

## Visual Tone

Recommended qualities:

- warm neutral base
- soft paper-like surfaces
- ink-like text
- restrained accent colors
- subtle ruled lines or section dividers
- compact labels
- readable long-form text

Avoid:

- oversized SaaS dashboard cards
- marketing-style hero sections
- decorative gradient blobs
- purple-heavy default palettes
- UI that looks like employee management software
- raw data tables as the primary experience

## Layout Model

Use a Chronicle layout:

- top bar for current actor, week, and save/load
- section navigation for Now, Self, People, Places, Plan, Story
- main page area for the selected section
- contextual detail sheet for selected entities
- action drawer or choice area for available interactions

The high-school skin may make these feel like planner pages, rosters, campus notes, and weekly recaps, but the structure should remain reusable.

## Component Inventory

### Chronicle Page

Full-page section container for Now, Self, People, Places, Plan, and Story.

Should support:

- title
- short context line
- main content
- optional right-side or bottom detail sheet

### Section Navigation

Stable navigation for the six Life Chronicle sections.

Should support:

- Now
- Self
- People
- Places
- Plan
- Story
- selected state
- compact labels that can survive later life-stage skins

The high-school skin can change page subtitles and empty-state language, but it should not rename component-level navigation concepts to school-only terms.

### Entity List

Used for people, places, clubs, subjects, and rumors.

Should support:

- search
- kind filters
- tag filters
- selected state
- hidden/known-only empty states

### Entity Detail Sheet

Used when selecting an entity.

Should show:

- name
- kind
- tags
- location
- concise component groups
- relationships
- action menu

Should default to known-only player-facing data. Developer/debug affordances can expose raw JSON later.

### Action Choice Card

Used for available and locked actions.

Should show:

- action name
- category
- target
- action cost
- travel cost when relevant
- lock reason when unavailable

Available cards should have a clear add-to-plan affordance.

### Weekly Plan Slot

Represents one planned action.

Should show:

- slot number
- action name
- target
- cost breakdown
- travel path when non-local
- remove/reorder controls

### Plan Budget Strip

Shows:

- used actions
- remaining actions
- budget
- invalid state

### Chronicle Recap

Shows resolved week output.

Priority:

- rendered text lines
- major changes
- events
- reactions
- round details

### Change Note

Small record for state changes.

Examples:

- `Stress 20 -> 10`
- `Familiarity with Aki 10 -> 15`
- `Kenji rumor knowledge 0 -> 1`

### Knowledge Topic Row

Shows actor knowledge:

- known or unknown state
- display name
- related rumor if known or allowed

### Error Banner

Shows API errors:

- stable code
- friendly message
- optional details disclosure

## Copy Rules

Use player-facing labels:

- "Known"
- "Unknown"
- "Available"
- "Locked"
- "This week"
- "What happened"
- "People"
- "Places"
- "Plan"
- "Story"

Avoid implementation terms in normal UI:

- entity ID
- component index
- runtime world
- target query
- action affordance
- opaque component

These can appear in debug-only views.

## Accessibility And Usability

- Text should fit in cards and buttons at desktop window sizes.
- Buttons should use icons only when the icon is familiar and labelled by tooltip or accessible text.
- Locked states need text, not color alone.
- Long recap text should be comfortably readable.
- Plan slots should not shift size when validation changes.
- Keyboard interaction should eventually support selecting targets, adding actions, and resolving the week.

## High-School Skin Notes

The first skin can use:

- muted school accent colors
- notebook-like section dividers
- roster language for classmates and staff
- campus language for places
- rumor note language for story content

Do not hardcode these assumptions into reusable component names. Prefer neutral names like `EntityDetailSheet`, `ChronicleRecap`, and `PlanSlot`.

## Milestone 19 Handoff Rules

- Start with the six Life Chronicle sections before adding special-case pages.
- Use the Milestone 17 API facade response shapes as the frontend data contract.
- Implement readable empty and error states from the beginning.
- Prefer choice cards, detail sheets, recaps, and notes over raw tables.
- Keep the UI pleasant at normal desktop sizes before optimizing smaller layouts.

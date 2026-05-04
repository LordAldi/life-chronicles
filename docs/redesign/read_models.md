# Screen-Level Read Models

## Principle

The player UI should not ask for a generic entity and decide what to render. It should ask for the exact screen it is rendering.

Good:

```text
today_view({ actorDefName })
entity_page_view({ actorDefName, entityDefName })
activity_board_view({ actorDefName, picks })
```

Avoid using this as the player UI foundation:

```text
entity_panel({ entityDefName, actorContext, knownOnly })
```

`entity_panel` remains useful for debugging and authoring. Player screens should use compact, typed read models.

## Common Types

All player-facing read models should use common display helpers:

```ts
type EntityLinkView = {
  defName: string;
  displayName: string;
  kind: string;
  tags: string[];
};

type ResourceChipView = {
  id: string;
  label: string;
  value: string;
  tone: "neutral" | "good" | "warning" | "bad" | "story";
};

type ActionCardView = {
  actionId: string;
  title: string;
  description?: string;
  category?: string;
  target: EntityLinkView;
  cost: string;
  outcome?: string;
  isAvailable: boolean;
  lockedReason?: string;
  plannedCount: number;
};

type ChangeChipView = {
  id: string;
  label: string;
  before?: string;
  after?: string;
  delta?: string;
  tone: "neutral" | "good" | "warning" | "bad" | "story";
};
```

These shapes are intentionally display-oriented. The engine can still own raw components internally.

## Requests

```ts
type TodayViewRequest = {
  actorDefName: string;
};

type ActivityBoardViewRequest = {
  actorDefName: string;
  picks: DraftPlanPick[];
};

type EntityPageViewRequest = {
  actorDefName: string;
  entityDefName: string;
};

type WeekPlanViewRequest = {
  actorDefName: string;
  picks: DraftPlanPick[];
};

type StoryFeedViewRequest = {
  actorDefName: string;
  cursor?: string;
  limit?: number;
};
```

All requests are from an actor perspective. Player-facing responses default to known-only filtering.

## Today View

```ts
type TodayView = {
  actor: EntityLinkView;
  clock: { week: number; tick: number };
  location?: EntityLinkView;
  resources: ResourceChipView[];
  scene: {
    title: string;
    body: string[];
    links: EntityLinkView[];
  };
  choices: ActionCardView[];
  recentChanges: ChangeChipView[];
  suggestions: ActionCardView[];
};
```

The first implementation can derive the scene from available state, known rumors, and current location. It does not need a new simulation event system.

## Activity Board View

```ts
type ActivityBoardView = {
  actor: EntityLinkView;
  budget: { total: number; used: number; remaining: number; isValid: boolean };
  categories: Array<{ id: string; label: string; actions: ActionCardView[] }>;
  suggested: ActionCardView[];
  errors: Array<{ code: string; message: string }>;
};
```

Actions should be grouped by player-facing category. Locked actions can be included with friendly reasons, but wrong-target technical noise should be hidden from normal play.

## Entity Page View

```ts
type EntityPageView =
  | PersonPageView
  | PlacePageView
  | RumorPageView
  | GroupPageView
  | SubjectPageView
  | GenericEntityPageView;
```

Each variant includes:

```ts
type EntityPageBase = {
  pageKind: "person" | "place" | "rumor" | "group" | "subject" | "generic";
  header: {
    entity: EntityLinkView;
    title: string;
    subtitle?: string;
    status?: string;
    location?: EntityLinkView;
    tags: string[];
  };
  summary: string[];
  actions: ActionCardView[];
  related: EntityLinkView[];
  debugAvailable: boolean;
};
```

Variant-specific sections add only player-facing fields:

- person: relationship, known facts, memories, current situation
- place: people here, activities, local hooks, connected places
- rumor: heat, credibility, subject, location, recent spread
- group: members, role, current focus
- subject: progress, related people, study actions
- generic: facts and links

No variant should expose raw component maps by default.

## Week Plan View

```ts
type WeekPlanView = {
  actor: EntityLinkView;
  budget: { total: number; used: number; remaining: number; isValid: boolean };
  slots: Array<{
    slot: number;
    title: string;
    target: EntityLinkView;
    cost: string;
    travel?: EntityLinkView[];
    isValid: boolean;
  }>;
  errors: Array<{ code: string; message: string }>;
  canResolve: boolean;
};
```

## Story Feed View

```ts
type StoryFeedView = {
  actor: EntityLinkView;
  items: Array<{
    id: string;
    title: string;
    body: string[];
    links: EntityLinkView[];
    changes: ChangeChipView[];
    actions: ActionCardView[];
  }>;
  nextCursor?: string;
};
```

The first implementation can include the latest in-session resolution and known rumors. It does not need persistent long-term history yet.

## Known-Only Rules

Read models must:

- hide unknown rumor entities from player-facing pages
- hide knowledge fields the actor does not know
- hide actions gated behind unknown knowledge
- present friendly locked reasons
- return safe empty states instead of leaking hidden IDs

Debug APIs may expose raw details through Options.


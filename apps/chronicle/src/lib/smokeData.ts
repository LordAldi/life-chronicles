import type {
  ActionMenuEntryInspectionView,
  ActionMenuInspectionView,
  ActionMenuPanelView,
  ApiErrorView,
  EntityDirectoryEntryView,
  EntityDirectoryRequest,
  EntityDirectoryView,
  EntityInspectionView,
  EntityPanelRequest,
  EntityPanelView,
  EntityReferenceView,
  GameSummaryView,
  KnowledgePanelView,
  PlanPickInput,
  PlanPreviewRequest,
  SaveClock,
  SaveSummaryView,
  WeekResolutionReportView,
  WeeklyPlanEntryReportView,
  WeeklyPlanReportView
} from "./api";

let currentClock: SaveClock = { tick: 0, week: 0 };
let savedClock: SaveClock = { tick: 1, week: 1 };

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function ref(
  defName: string,
  displayName: string,
  kind: string,
  tags: string[],
  entityId = 1
): EntityReferenceView {
  return { entityId, defName, displayName, kind, tags };
}

const player = ref("Actor_Player", "Player", "player", ["student", "player"], 1);
const aki = ref("Actor_Aki", "Aki", "student", ["student"], 2);
const kenji = ref("Actor_Kenji", "Kenji", "student", ["student"], 3);
const tanaka = ref("Staff_Tanaka", "Ms. Tanaka", "generic", ["staff"], 4);
const literatureClub = ref("Club_Literature", "Literature Club", "generic", ["club"], 5);
const courtyard = ref("Zone_Courtyard", "Courtyard", "location", ["location", "rumor_source"], 6);
const library = ref("Zone_Library", "Library", "location", ["location", "study_location"], 7);
const math = ref("Subject_Math", "Math", "subject", ["subject"], 8);
const rumor = ref("Rumor_Kenji_Courtyard_Argument", "Courtyard Argument", "rumor", ["rumor"], 9);
const homeroom = ref("Zone_Homeroom1A", "Homeroom 1-A", "location", ["location"], 10);

const entities = [player, aki, kenji, tanaka, literatureClub, courtyard, library, math, rumor];

const peopleEntries: EntityDirectoryEntryView[] = [
  { entity: player, parentLocation: homeroom, tags: player.tags },
  { entity: aki, parentLocation: library, tags: aki.tags },
  { entity: kenji, parentLocation: courtyard, tags: kenji.tags },
  { entity: tanaka, parentLocation: homeroom, tags: tanaka.tags },
  { entity: literatureClub, parentLocation: library, tags: literatureClub.tags }
];

const placeEntries: EntityDirectoryEntryView[] = [
  { entity: courtyard, parentLocation: ref("School_NorthbridgeHigh", "Northbridge High", "location", ["location"], 11), tags: courtyard.tags },
  { entity: library, parentLocation: ref("School_NorthbridgeHigh", "Northbridge High", "location", ["location"], 11), tags: library.tags }
];

function summary(): GameSummaryView {
  return {
    clock: currentClock,
    configs: [{ id: "core.weekly_action_economy", displayName: "weekly action economy" }],
    components: [
      { id: "Description", displayName: "Description" },
      { id: "Location", displayName: "Location" },
      { id: "Knowledge", displayName: "Knowledge" }
    ],
    effects: [{ id: "modifyComponentField", displayName: "Modify Component Field" }],
    events: [{ id: "core.event.studied", displayName: "Studied" }],
    requirements: [{ id: "actorHasComponent", displayName: "Actor Has Component" }],
    templates: [{ id: "core.text.study", displayName: "Study" }],
    reactions: [{ id: "core.reaction.academic_respect", displayName: "Academic Respect" }],
    knowledge: [{ id: "core.knowledge.kenji_courtyard_argument", displayName: "Kenji's Courtyard Argument" }],
    entityCount: 42,
    actionCount: 15,
    playableActors: [player]
  };
}

function actionEntry(
  actionId: string,
  displayName: string,
  category: string,
  isAvailable: boolean,
  reason = "Requirements are not met."
): ActionMenuEntryInspectionView {
  return {
    actionId,
    displayName,
    category,
    cost: { weeklyActions: 1 },
    isAvailable,
    lockedReasons: isAvailable ? [] : [{ code: "locked", message: reason }]
  };
}

function menuEntries(targetDefName: string, priorPicks: PlanPickInput[] = []): ActionMenuEntryInspectionView[] {
  const knowsRumor =
    currentClock.week > 0 ||
    priorPicks.some((pick) => pick.action_id === "core.rumor.look_for_rumors");

  if (targetDefName === "Actor_Aki") {
    return [
      actionEntry("core.social.hang_out", "Hang Out", "Social", true),
      actionEntry("core.school.help_classmate", "Help Classmate", "School", true),
      actionEntry("core.rumor.share_rumor", "Share Rumor", "Rumor", knowsRumor, "You do not know a rumor to share yet.")
    ];
  }
  if (targetDefName === "Actor_Kenji") {
    return [
      actionEntry("core.social.hang_out", "Hang Out", "Social", true),
      actionEntry(
        "core.rumor.confront_kenji_argument",
        "Confront Kenji",
        "Rumor",
        knowsRumor,
        "You have not learned the courtyard rumor yet."
      )
    ];
  }
  if (targetDefName === "Zone_Courtyard") {
    return [actionEntry("core.rumor.look_for_rumors", "Look For Rumors", "Rumor", true)];
  }
  if (targetDefName === "Zone_Library") {
    return [actionEntry("core.academics.study", "Study", "Academics", true)];
  }
  if (targetDefName === "Subject_Math") {
    return [actionEntry("core.academics.study", "Study", "Academics", true)];
  }
  if (targetDefName === "Club_Literature") {
    return [actionEntry("core.school.attend_club", "Attend Club", "School", true)];
  }
  return [actionEntry("core.self.rest", "Rest", "Self", false, "This action only targets yourself.")];
}

function actionMenuView(target: EntityReferenceView, priorPicks: PlanPickInput[] = []): ActionMenuPanelView {
  const entries = menuEntries(target.defName, priorPicks);
  return {
    actor: player,
    target,
    knownOnly: true,
    availableOnly: false,
    entries,
    availableCount: entries.filter((entry) => entry.isAvailable).length,
    lockedCount: entries.filter((entry) => !entry.isAvailable).length
  };
}

function inspectionActionMenu(target: EntityReferenceView): ActionMenuInspectionView {
  const menu = actionMenuView(target);
  return {
    actor: menu.actor,
    target: menu.target,
    entries: menu.entries,
    availableCount: menu.availableCount,
    lockedCount: menu.lockedCount
  };
}

function entityPanel(request: EntityPanelRequest): EntityPanelView {
  const entity = entities.find((item) => item.defName === request.entityDefName) ?? player;
  const parentLocation = entity.defName.startsWith("Actor")
    ? entity.defName === "Actor_Aki"
      ? library
      : entity.defName === "Actor_Kenji"
        ? courtyard
        : homeroom
    : null;

  const inspection: EntityInspectionView = {
    entityId: entity.entityId ?? 1,
    defName: entity.defName,
    displayName: entity.displayName,
    kind: entity.kind,
    tags: entity.tags,
    parentLocation,
    children:
      entity.defName === "Zone_Courtyard"
        ? [kenji]
        : entity.defName === "Zone_Library"
          ? [aki, literatureClub]
          : [],
    relationships:
      entity.defName === "Actor_Aki" || entity.defName === "Actor_Kenji"
        ? [
            {
              relationship: ref(`Relationship_Player_${entity.defName}`, `Player -> ${entity.displayName}`, "relationship", ["relationship"], 20),
              direction: "incoming",
              source: player,
              target: entity,
              fields: { trust: 12, familiarity: 18, respect: 4 },
              tags: ["classmate"]
            }
          ]
        : [],
    components: [
      { componentName: "Description", data: { name: entity.displayName, adjectives: entity.tags } },
      { componentName: "Location", data: parentLocation ? { parentID: parentLocation.defName } : {} },
      { componentName: "StudentState", data: { energy: 62, stress: 24 } },
      { componentName: "Academics", data: { math: 42, science: 38, literature: 51 } },
      { componentName: "Knowledge", data: { kenjiCourtyardArgument: currentClock.week > 0 ? 1 : 0 } }
    ],
    actionMenu: inspectionActionMenu(entity)
  };

  return { entity: inspection, perspective: player, knownOnly: request.knownOnly ?? true };
}

function directory(request: EntityDirectoryRequest): EntityDirectoryView {
  let entries = [...peopleEntries, ...placeEntries, { entity: math, parentLocation: null, tags: math.tags }, { entity: rumor, parentLocation: courtyard, tags: rumor.tags }];
  if (request.tags?.length) {
    entries = entries.filter((entry) => entry.tags.some((tag) => request.tags?.includes(tag)));
  }
  if (request.kinds?.length) {
    entries = entries.filter((entry) => request.kinds?.includes(entry.entity.kind));
  }
  return { perspective: player, knownOnly: request.knownOnly ?? true, entries };
}

function knowledge(): KnowledgePanelView {
  const known = currentClock.week > 0;
  return {
    actor: player,
    knownCount: known ? 1 : 0,
    unknownCount: known ? 0 : 1,
    topics: [
      {
        knowledgeId: "core.knowledge.kenji_courtyard_argument",
        displayName: "Kenji's Courtyard Argument",
        isKnown: known,
        relatedRumor: known ? rumor : null
      }
    ]
  };
}

function planPreview(request: PlanPreviewRequest): WeeklyPlanReportView {
  const entries: WeeklyPlanEntryReportView[] = request.picks.map((pick, index) => {
    const target = entities.find((item) => item.defName === pick.target_def_name) ?? courtyard;
    const travelCost = index === 0 && target.defName === "Zone_Courtyard" ? 1 : 0;
    const displayName =
      menuEntries(target.defName, request.picks.slice(0, index)).find((entry) => entry.actionId === pick.action_id)
        ?.displayName ?? pick.action_id;
    return {
      slot: index + 1,
      actionId: pick.action_id,
      displayName,
      target,
      weeklyActionCost: 1,
      actionWeeklyCost: 1,
      travelWeeklyCost: travelCost,
      totalWeeklyCost: 1 + travelCost,
      travel:
        travelCost > 0
          ? { from: homeroom, to: target, path: [homeroom, courtyard], weeklyActionCost: travelCost }
          : null
    };
  });
  const used = entries.reduce((sum, entry) => sum + entry.totalWeeklyCost, 0);
  const errors: ApiErrorView[] =
    used > 5 ? [{ code: "budget_exceeded", message: "Plan uses more actions than the weekly budget.", details: {} }] : [];
  return {
    actor: player,
    budget: 5,
    used,
    remaining: 5 - used,
    isValid: errors.length === 0,
    entries,
    errors
  };
}

export function smokeWeekResolution(): WeekResolutionReportView {
  currentClock = { tick: 1, week: 1 };
  const playerPlan = planPreview({
    actorDefName: "Actor_Player",
    picks: [
      { action_id: "core.rumor.look_for_rumors", target_def_name: "Zone_Courtyard" },
      { action_id: "core.rumor.confront_kenji_argument", target_def_name: "Actor_Kenji" }
    ]
  });
  const roundOneEvent = { sequence: 1, slot: 1, action_id: "core.rumor.look_for_rumors", event_type: "core.event.rumor_found", source: "Actor_Player", target: "Zone_Courtyard", location: "Zone_Courtyard", tags: ["rumor"], payload: { rumor: "Rumor_Kenji_Courtyard_Argument" } };
  const roundTwoEvent = { sequence: 2, slot: 2, action_id: "core.rumor.confront_kenji_argument", event_type: "core.event.rumor_confronted", source: "Actor_Player", target: "Actor_Kenji", location: "Zone_Courtyard", tags: ["rumor", "social"], payload: {} };
  const roundTwoReaction = { sequence: 1, round: 2, timing: "sameRoundPost" as const, reaction_id: "core.reaction.social_reciprocity", event_sequence: 2, observer_def_name: "Actor_Kenji", source_def_name: "Actor_Player", target_def_name: "Actor_Kenji", commands: [], changes: [], errors: [] };

  return {
    finalClock: { tick: 1, week: 1 },
    schedule: {
      playerPlan,
      npcPlans: [{ actor: aki, picks: [], plan: planPreview({ actorDefName: "Actor_Aki", picks: [] }), selectedCandidateScores: [], consideredCandidateCount: 8 }],
      actorPlans: [],
      roundCount: 2
    },
    rounds: [
      {
        round: 1,
        actorResults: [{ actor: player, source: "player", slot: 1, entry: playerPlan.entries[0], commands: [], eventLog: { events: [roundOneEvent] }, changes: [{ entity_def_name: "Actor_Player", component: "Knowledge", field: "kenjiCourtyardArgument", before: 0, after: 1 }], outputRequests: [], renderedTextLog: { renderedText: [] }, errors: [] }],
        commands: [],
        eventLog: { events: [roundOneEvent] },
        reactions: [],
        changes: [{ entity_def_name: "Actor_Player", component: "Knowledge", field: "kenjiCourtyardArgument", before: 0, after: 1 }],
        outputRequests: [],
        renderedTextLog: { renderedText: [{ slot: 1, action_id: "core.rumor.look_for_rumors", template_id: "core.text.look_for_rumors", variant_id: "a", text: "You listen near the courtyard and piece together a tense argument around Kenji." }] },
        errors: []
      },
      {
        round: 2,
        actorResults: [{ actor: player, source: "player", slot: 2, entry: playerPlan.entries[1], commands: [], eventLog: { events: [roundTwoEvent] }, changes: [{ entity_def_name: "Relationship_Player_Actor_Kenji", component: "Relationship", field: "familiarity", before: 6, after: 8 }], outputRequests: [], renderedTextLog: { renderedText: [] }, errors: [] }],
        commands: [],
        eventLog: { events: [roundTwoEvent] },
        reactions: [roundTwoReaction],
        changes: [{ entity_def_name: "Relationship_Player_Actor_Kenji", component: "Relationship", field: "familiarity", before: 6, after: 8 }],
        outputRequests: [],
        renderedTextLog: { renderedText: [{ slot: 2, action_id: "core.rumor.confront_kenji_argument", template_id: "core.text.confront", variant_id: "a", text: "You ask Kenji about the courtyard argument; the answer is careful, but not empty." }] },
        errors: []
      }
    ],
    commands: [],
    eventLog: { events: [roundOneEvent, roundTwoEvent] },
    reactions: [roundTwoReaction],
    changes: [
      { entity_def_name: "Actor_Player", component: "Knowledge", field: "kenjiCourtyardArgument", before: 0, after: 1 },
      { entity_def_name: "Relationship_Player_Actor_Kenji", component: "Relationship", field: "familiarity", before: 6, after: 8 }
    ],
    outputRequests: [],
    renderedTextLog: { renderedText: [] },
    errors: []
  };
}

export async function smokeInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (command === "load_game") {
    currentClock = { tick: 0, week: 0 };
    return clone(summary()) as T;
  }
  if (command === "game_summary") {
    return clone(summary()) as T;
  }
  if (command === "entity_panel") {
    return clone(entityPanel((args?.request ?? {}) as EntityPanelRequest)) as T;
  }
  if (command === "entity_directory") {
    return clone(directory((args?.request ?? {}) as EntityDirectoryRequest)) as T;
  }
  if (command === "action_menu") {
    const request = (args?.request ?? {}) as { targetDefName?: string };
    const target = entities.find((item) => item.defName === request.targetDefName) ?? aki;
    return clone(actionMenuView(target)) as T;
  }
  if (command === "knowledge") {
    return clone(knowledge()) as T;
  }
  if (command === "plan_preview") {
    return clone(planPreview((args?.request ?? {}) as PlanPreviewRequest)) as T;
  }
  if (command === "plan_action_menu") {
    const request = (args?.request ?? {}) as { targetDefName?: string; priorPicks?: PlanPickInput[] };
    const target = entities.find((item) => item.defName === request.targetDefName) ?? aki;
    return clone(actionMenuView(target, request.priorPicks ?? [])) as T;
  }
  if (command === "npc_plans") {
    return clone([{ actor: aki, picks: [], plan: planPreview({ actorDefName: "Actor_Aki", picks: [] }), selectedCandidateScores: [], consideredCandidateCount: 8 }]) as T;
  }
  if (command === "resolve_week") {
    currentClock = { tick: 1, week: 1 };
    return clone(smokeWeekResolution()) as T;
  }
  if (command === "save_game") {
    savedClock = currentClock;
    return clone({ path: (args?.path as string) ?? "saves/week1.json", saveVersion: 1, engineVersion: "smoke", clock: savedClock, activeMods: [{ modId: "core", version: "smoke" }], entityCount: 42 } satisfies SaveSummaryView) as T;
  }
  if (command === "load_save") {
    currentClock = savedClock;
    return clone(summary()) as T;
  }
  throw { code: "smoke_unknown_command", message: `No smoke response for ${command}`, details: {} };
}

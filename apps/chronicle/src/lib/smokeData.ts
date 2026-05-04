import type {
  ActionMenuEntryInspectionView,
  ActionMenuInspectionView,
  ActionMenuPanelView,
  ActivityBoardView,
  ActivityBoardViewRequest,
  ApiErrorView,
  EntityPageView,
  EntityPageViewRequest,
  EntityDirectoryEntryView,
  EntityDirectoryRequest,
  EntityDirectoryView,
  EntityInspectionView,
  EntityPanelRequest,
  EntityPanelView,
  EntityReferenceView,
  GeneratedWorldResultView,
  GenerationCatalogView,
  GenerateWorldRequest,
  GameSummaryView,
  CalendarClockView,
  GoalHookView,
  KnowledgePanelView,
  PlanPickInput,
  PlanPreviewRequest,
  PlayerDirectoryView,
  PlayerDirectoryViewRequest,
  RumorPanelView,
  SaveClock,
  SaveSummaryView,
  StoryFeedView,
  StoryFeedViewRequest,
  StartProfileCatalogView,
  TodayView,
  TodayViewRequest,
  UiActionCardView,
  UiEntityLinkView,
  WeekPlanView,
  WeekPlanViewRequest,
  WeekResolutionReportView,
  WeeklyPlanEntryReportView,
  WeeklyPlanReportView
} from "./api";

let currentClock: SaveClock = { tick: 0, week: 0 };
let savedClock: SaveClock = { tick: 1, week: 1 };
let generatedMode = false;

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

const weekdays = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const shortWeekdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const months = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December"
];
const shortMonths = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

function gameDate(date: Date) {
  const weekday = weekdays[date.getUTCDay()];
  const shortWeekday = shortWeekdays[date.getUTCDay()];
  const monthName = months[date.getUTCMonth()];
  const shortMonth = shortMonths[date.getUTCMonth()];
  const day = date.getUTCDate();
  const year = date.getUTCFullYear();
  return {
    year,
    month: date.getUTCMonth() + 1,
    day,
    weekday,
    monthName,
    shortMonth,
    label: `${shortWeekday}, ${shortMonth} ${day}`,
    longLabel: `${weekday}, ${shortMonth} ${day}, ${year}`
  };
}

function calendar(clock: SaveClock = currentClock): CalendarClockView {
  const daysPerTurn = 7;
  const rangeStartDate = new Date(Date.UTC(2026, 3, 6 + clock.week * daysPerTurn));
  const rangeEndDate = new Date(rangeStartDate);
  rangeEndDate.setUTCDate(rangeEndDate.getUTCDate() + daysPerTurn - 1);
  const rangeStart = gameDate(rangeStartDate);
  const rangeEnd = gameDate(rangeEndDate);
  const weekNumber = clock.week + 1;
  const dateRangeLabel =
    rangeStart.year === rangeEnd.year && rangeStart.month === rangeEnd.month
      ? `${rangeStart.shortMonth} ${rangeStart.day} - ${rangeEnd.day}`
      : rangeStart.year === rangeEnd.year
        ? `${rangeStart.shortMonth} ${rangeStart.day} - ${rangeEnd.shortMonth} ${rangeEnd.day}`
        : `${rangeStart.shortMonth} ${rangeStart.day}, ${rangeStart.year} - ${rangeEnd.shortMonth} ${rangeEnd.day}, ${rangeEnd.year}`;
  return {
    tick: clock.tick,
    week: clock.week,
    weekNumber,
    weekLabel: `Week ${weekNumber}`,
    date: rangeStart,
    rangeStart,
    rangeEnd,
    dateLabel: rangeStart.longLabel,
    dateRangeLabel,
    termLabel: "Spring Term",
    seasonLabel: "Spring",
    schoolYearLabel: "Northbridge Year 1",
    daysPerTurn
  };
}

function token(id: string, label: string, tone: string, color: string, icon: string) {
  return { id, label, tone, color, icon };
}

function actionSignal(
  id: string,
  label: string,
  value: number,
  kind: string,
  tone: string,
  color: string,
  icon: string
) {
  return {
    id,
    label,
    value,
    displayValue: kind === "cost" ? `${Math.abs(value)} moment` : value > 0 ? `+${value}` : `${value}`,
    kind,
    tone,
    token: token(id, label, tone, color, icon)
  };
}

function signalPercent(value: number, max = 100) {
  return Math.max(0, Math.min(max, value));
}

function actionGroupId(action: UiActionCardView, kind: string): string {
  const words = [action.actionId, action.title, action.category ?? "", action.presentation?.categoryLabel ?? "", action.presentation?.tone ?? ""]
    .join(" ")
    .toLowerCase();
  if (kind === "rumor" || words.includes("rumor") || words.includes("argument")) return "investigate";
  if (words.includes("study") || words.includes("academic") || words.includes("mind")) return "study";
  if (words.includes("social") || words.includes("hang") || words.includes("help") || words.includes("club")) return "relationship";
  if (kind === "place") return "local";
  return "spend_time";
}

function actionGroupMeta(id: string) {
  if (id === "investigate") return { title: "Investigate", summary: "Moves that uncover, test, or shape what people think they know.", tone: "rumor" };
  if (id === "study") return { title: "Study", summary: "Moves that push subjects, skills, and school pressure forward.", tone: "mind" };
  if (id === "relationship") return { title: "Relationship", summary: "Moves that spend time with people and shift social standing.", tone: "social" };
  if (id === "local") return { title: "Local Actions", summary: "Moves that make sense because of where you are looking.", tone: "place" };
  return { title: "Spend Time", summary: "General moves that spend moments with this part of the world.", tone: "life" };
}

function actionGroups(actions: UiActionCardView[], kind: string) {
  const groups = new Map<string, UiActionCardView[]>();
  for (const action of actions) {
    const id = actionGroupId(action, kind);
    groups.set(id, [...(groups.get(id) ?? []), action]);
  }
  return [...groups.entries()].map(([id, actions]) => ({ id, ...actionGroupMeta(id), actions }));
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

function uiLink(entity: EntityReferenceView): UiEntityLinkView {
  return {
    defName: entity.defName,
    displayName: entity.displayName,
    kind: entity.kind,
    tags: entity.tags
  };
}

const player = ref("Actor_Player", "Player", "player", ["student", "player"], 1);
const aki = ref("Actor_Aki", "Aki", "student", ["student"], 2);
const kenji = ref("Actor_Kenji", "Kenji", "student", ["student"], 3);
const tanaka = ref("Staff_Tanaka", "Ms. Tanaka", "generic", ["staff"], 4);
const literatureClub = ref("Club_Literature", "Literature Club", "generic", ["club"], 5);
const studyGroup = ref("Club_StudyGroup", "Study Group", "generic", ["club", "study_group"], 12);
const sportsClub = ref("Club_Sports", "Sports Club", "generic", ["club", "sports_club"], 13);
const courtyard = ref("Zone_Courtyard", "Courtyard", "location", ["location", "rumor_source"], 6);
const library = ref("Zone_Library", "Library", "location", ["location", "study_location"], 7);
const sportsField = ref("Zone_SportsField", "Sports Field", "location", ["location", "sports_field", "rumor_source"], 14);
const math = ref("Subject_Math", "Math", "subject", ["subject"], 8);
const physicalEducation = ref("Subject_PhysicalEducation", "Physical Education", "subject", ["subject"], 15);
const rumor = ref("Rumor_Kenji_Courtyard_Argument", "Courtyard Argument", "rumor", ["rumor"], 9);
const akiRumor = ref("Rumor_Aki_Library_StudyGroup", "Aki's Study Group", "rumor", ["rumor"], 16);
const tryoutRumor = ref("Rumor_Coach_Sports_Tryouts", "Tryout Practice", "rumor", ["rumor"], 17);
const homeroom = ref("Zone_Homeroom1A", "Homeroom 1-A", "location", ["location"], 10);
const generatedStudent = ref("Actor_GeneratedStudent_0001", "Mika Rowan", "student", ["student"], 30);

const entities = [
  player,
  aki,
  kenji,
  tanaka,
  literatureClub,
  studyGroup,
  sportsClub,
  courtyard,
  library,
  sportsField,
  math,
  physicalEducation,
  rumor,
  akiRumor,
  tryoutRumor,
  generatedStudent
];

const peopleEntries: EntityDirectoryEntryView[] = [
  { entity: player, parentLocation: homeroom, tags: player.tags },
  { entity: aki, parentLocation: library, tags: aki.tags },
  { entity: kenji, parentLocation: courtyard, tags: kenji.tags },
  { entity: tanaka, parentLocation: homeroom, tags: tanaka.tags },
  { entity: literatureClub, parentLocation: library, tags: literatureClub.tags },
  { entity: studyGroup, parentLocation: library, tags: studyGroup.tags },
  { entity: sportsClub, parentLocation: sportsField, tags: sportsClub.tags },
  { entity: generatedStudent, parentLocation: homeroom, tags: generatedStudent.tags }
];

const placeEntries: EntityDirectoryEntryView[] = [
  { entity: courtyard, parentLocation: ref("School_NorthbridgeHigh", "Northbridge High", "location", ["location"], 11), tags: courtyard.tags },
  { entity: library, parentLocation: ref("School_NorthbridgeHigh", "Northbridge High", "location", ["location"], 11), tags: library.tags },
  { entity: sportsField, parentLocation: ref("School_NorthbridgeHigh", "Northbridge High", "location", ["location"], 11), tags: sportsField.tags }
];

function generatedPeopleEntries(): EntityDirectoryEntryView[] {
  const locations = [homeroom, courtyard, library];
  const firstNames = [
    "Mika",
    "Noah",
    "Iris",
    "Theo",
    "Lena",
    "Jules",
    "Mina",
    "Owen",
    "Sora",
    "Nina",
    "Ezra",
    "Rhea"
  ];
  const lastNames = ["Rowan", "Vale", "Chen", "Patel", "Stone", "Reed", "Hart", "Moon"];
  const students = Array.from({ length: 72 }, (_, index) => {
    const first = firstNames[index % firstNames.length];
    const last = lastNames[Math.floor(index / firstNames.length) % lastNames.length];
    const entity = ref(
      `Actor_GeneratedStudent_${String(index + 1).padStart(4, "0")}`,
      `${first} ${last}`,
      "student",
      ["student"],
      40 + index
    );
    return { entity, parentLocation: locations[index % locations.length], tags: entity.tags };
  });
  const staff = Array.from({ length: 12 }, (_, index) => {
    const entity = ref(
      `Staff_Generated_${String(index + 1).padStart(4, "0")}`,
      `Faculty ${index + 1}`,
      "generic",
      ["staff"],
      160 + index
    );
    return { entity, parentLocation: locations[index % locations.length], tags: entity.tags };
  });
  const groups = Array.from({ length: 8 }, (_, index) => {
    const entity = ref(
      `Club_Generated_${String(index + 1).padStart(4, "0")}`,
      `Club ${index + 1}`,
      "generic",
      ["club"],
      190 + index
    );
    return { entity, parentLocation: locations[index % locations.length], tags: entity.tags };
  });
  return [...students, ...staff, ...groups];
}

function generatedPlaceEntries(): EntityDirectoryEntryView[] {
  const campus = ref("School_NorthbridgeHigh", "Northbridge High", "location", ["location"], 11);
  const names = [
    "West Hall",
    "Music Room",
    "Practice Gym",
    "Nurse Office",
    "Cafeteria",
    "Art Studio",
    "Science Lab",
    "Student Lounge",
    "Bus Stop",
    "Riverside Cafe",
    "Corner Market",
    "Old Arcade"
  ];
  return Array.from({ length: 48 }, (_, index) => {
    const name = names[index % names.length];
    const cycle = Math.floor(index / names.length);
    const tags = index % 4 === 0 ? ["location", "public_place"] : ["location"];
    const entity = ref(
      `Zone_Generated_${String(index + 1).padStart(4, "0")}`,
      cycle === 0 ? name : `${name} ${cycle + 1}`,
      "location",
      tags,
      220 + index
    );
    return { entity, parentLocation: campus, tags };
  });
}

function summary(): GameSummaryView {
  return {
    clock: currentClock,
    calendar: calendar(currentClock),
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
    rumorPropagation: [{ id: "core.rumor_spread.same_location", displayName: "Same Location Rumor Spread" }],
    aggregateUpdates: [{ id: "core.aggregate.population_group_weekly_mood", displayName: "Background Cohort Mood" }],
    entityCount: generatedMode ? 82 : 42,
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

  if (targetDefName === "Actor_Player") {
    return [actionEntry("core.self.rest", "Rest", "Self", true)];
  }
  if (targetDefName === "Actor_Aki") {
    return [
      actionEntry("core.social.hang_out", "Hang Out", "Social", true),
      actionEntry("core.social.help_classmate", "Help Classmate", "School", true),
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
  if (targetDefName === "Rumor_Kenji_Courtyard_Argument") {
    return knowsRumor
      ? [actionEntry("core.rumor.ignore_kenji_argument", "Ignore Rumor", "Rumor", true)]
      : [];
  }
  if (targetDefName === "Zone_Library") {
    return [
      actionEntry("core.academics.study", "Study", "Academics", true),
      actionEntry("core.rumor.ask_about_aki_library_study_group", "Ask About Aki's Study Group", "Rumor", true)
    ];
  }
  if (targetDefName === "Zone_SportsField") {
    return [
      actionEntry("core.sports.practice", "Practice Sport", "Sports", true),
      actionEntry("core.rumor.listen_for_tryout_rumor", "Listen For Tryout Rumor", "Rumor", true)
    ];
  }
  if (targetDefName === "Subject_Math") {
    return [actionEntry("core.academics.study", "Study", "Academics", true)];
  }
  if (targetDefName === "Subject_PhysicalEducation") {
    return [actionEntry("core.academics.study_physical_education", "Study Physical Education", "Academics", true)];
  }
  if (targetDefName === "Club_Literature") {
    return [actionEntry("core.club.attend", "Attend Club", "Club", true)];
  }
  if (targetDefName === "Club_StudyGroup") {
    return [actionEntry("core.club.attend", "Attend Club", "Club", true)];
  }
  if (targetDefName === "Club_Sports") {
    return [actionEntry("core.club.attend", "Attend Club", "Club", true)];
  }
  return [];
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

function plannedCount(entry: ActionMenuEntryInspectionView, target: EntityReferenceView, picks: PlanPickInput[]): number {
  return picks.filter((pick) => pick.action_id === entry.actionId && pick.target_def_name === target.defName).length;
}

function presentationForCategory(category?: string | null) {
  const source = (category ?? "Life").toLowerCase();
  if (source.includes("rumor")) return { tone: "rumor", icon: "RU", shortLabel: "RU", categoryLabel: "Rumor", sortPriority: 90 };
  if (source.includes("social")) return { tone: "social", icon: "SO", shortLabel: "SO", categoryLabel: "Social", sortPriority: 70 };
  if (source.includes("academic") || source.includes("school")) return { tone: "mind", icon: "MI", shortLabel: "MI", categoryLabel: "Mind", sortPriority: 80 };
  if (source.includes("sports") || source.includes("self") || source.includes("personal")) return { tone: "body", icon: "BO", shortLabel: "BO", categoryLabel: "Body", sortPriority: 60 };
  if (source.includes("club")) return { tone: "social", icon: "CL", shortLabel: "CL", categoryLabel: "Club", sortPriority: 65 };
  return { tone: "life", icon: "LI", shortLabel: "LI", categoryLabel: category ?? "Life", sortPriority: 40 };
}

function actionSignalsForEntry(entry: ActionMenuEntryInspectionView) {
  const signals = [
    actionSignal("resource.time", "Time", -1, "cost", "time", "#4b6f8f", "TM")
  ];
  if (entry.actionId.includes("rest")) {
    signals.push(actionSignal("stat.energy", "Energy", 10, "gain", "body", "#1f8a70", "EN"));
    signals.push(actionSignal("stat.stress", "Stress", -10, "relief", "pressure", "#a44168", "ST"));
  } else if (entry.actionId.includes("study_physical_education")) {
    signals.push(actionSignal("stat.physical_education", "Physical Education", 5, "gain", "body", "#7c8f2d", "PE"));
    signals.push(actionSignal("stat.energy", "Energy", -4, "cost", "body", "#1f8a70", "EN"));
  } else if (entry.actionId.includes("study")) {
    signals.push(actionSignal("stat.math", "Math", 5, "gain", "mind", "#346fc4", "MA"));
    signals.push(actionSignal("stat.stress", "Stress", 3, "risk", "pressure", "#a44168", "ST"));
  } else if (entry.actionId.includes("hang_out")) {
    signals.push(actionSignal("relationship.familiarity", "Familiarity", 5, "gain", "social", "#2f7fa7", "FA"));
    signals.push(actionSignal("stat.stress", "Stress", -2, "relief", "pressure", "#a44168", "ST"));
  } else if (entry.actionId.includes("share_rumor")) {
    signals.push(actionSignal("relationship.gossip", "Gossip", 2, "risk", "rumor", "#8f4f8b", "GO"));
    signals.push(actionSignal("stat.heat", "Heat", 2, "risk", "rumor", "#b24b5d", "HT"));
  } else if (entry.actionId.includes("rumor") || entry.actionId.includes("kenji_argument")) {
    signals.push(actionSignal("stat.heat", "Heat", 1, "risk", "rumor", "#b24b5d", "HT"));
  } else if (entry.actionId.includes("help_classmate")) {
    signals.push(actionSignal("relationship.trust", "Trust", 2, "gain", "bond", "#1f8a70", "TR"));
    signals.push(actionSignal("relationship.respect", "Respect", 2, "gain", "standing", "#9b6a22", "RP"));
  }
  return signals.slice(0, 6);
}

function actionCard(entry: ActionMenuEntryInspectionView, target: EntityReferenceView, picks: PlanPickInput[] = []): UiActionCardView {
  const presentation = presentationForCategory(entry.category);
  return {
    actionId: entry.actionId,
    title: entry.displayName,
    presentation,
    description: `Spend time with ${target.displayName}.`,
    category: entry.category,
    target: uiLink(target),
    cost: "1 moment",
    outcome: `Likely to move your ${presentation.categoryLabel.toLowerCase()} life forward.`,
    isAvailable: entry.isAvailable,
    lockedReason: entry.lockedReasons[0]?.message ?? null,
    plannedCount: plannedCount(entry, target, picks),
    signals: actionSignalsForEntry(entry)
  };
}

function pushActionUnique(actions: UiActionCardView[], action: UiActionCardView) {
  if (
    !actions.some(
      (existing) =>
        existing.actionId === action.actionId && existing.target.defName === action.target.defName
    )
  ) {
    actions.push(action);
  }
}

function goalHooks(relatedTo?: string, picks: PlanPickInput[] = [], limit = 6): GoalHookView[] {
  const knownKenjiRumor = currentClock.week > 0 || picks.some((pick) => pick.action_id === "core.rumor.look_for_rumors");
  const deadlineFor = (dueWeek: number, complete = false) => {
    const weeksRemaining = dueWeek - currentClock.week;
    const state = complete
      ? "complete"
      : currentClock.week > dueWeek
        ? "overdue"
        : currentClock.week === dueWeek
          ? "dueNow"
          : weeksRemaining <= 1
            ? "dueSoon"
            : "open";
    return {
      dueWeek,
      weeksRemaining,
      state,
      label:
        state === "complete"
          ? "Complete"
          : state === "overdue"
            ? "Overdue"
            : state === "dueNow"
              ? "Due now"
              : `Due Week ${dueWeek}`
    };
  };
  const goals = [
    {
      id: "core.goal.kenji_courtyard_argument",
      title: "Understand Kenji's Argument",
      summary: "Find out why the courtyard keeps orbiting Kenji's name.",
      kind: "rumor",
      status: knownKenjiRumor ? "complete" : deadlineFor(1).state,
      priority: 95,
      deadline: deadlineFor(1, knownKenjiRumor),
      consequence: {
        summary: "If the argument is ignored, the rumor gets louder and Kenji trusts you less.",
        timingLabel: "Immediate consequence"
      },
      entities: [rumor, kenji, courtyard],
      actions: [
        {
          ...actionCard(menuEntries(courtyard.defName, picks)[0], courtyard, picks),
          recommendationReason: "The courtyard is the fastest place to learn what people actually saw."
        },
        {
          ...actionCard(menuEntries(kenji.defName, picks)[1], kenji, picks),
          recommendationReason: "Once you have the thread, talking to Kenji can settle what the rumor is hiding."
        }
      ]
    },
    {
      id: "core.goal.aki_library_study_group",
      title: "Follow Aki's Library Thread",
      summary: "Aki may be connected to a study group forming around the library.",
      kind: "relationship",
      status: deadlineFor(2).state,
      priority: 88,
      deadline: deadlineFor(2),
      consequence: {
        summary: "If you wait too long, the study group closes ranks and Aki becomes harder to approach about it.",
        timingLabel: "Delayed by 1 week"
      },
      entities: [aki, library, akiRumor, studyGroup],
      actions: [
        {
          ...actionCard(menuEntries(library.defName, picks)[1], library, picks),
          recommendationReason: "The library rumor is time-sensitive and can unlock the group before it moves on."
        },
        {
          ...actionCard(menuEntries(aki.defName, picks)[0], aki, picks),
          recommendationReason: "Studying with Aki keeps the connection warm while you follow the rumor."
        }
      ]
    },
    {
      id: "core.goal.sports_tryout_rumor",
      title: "Check The Tryout Rumor",
      summary: "There is talk around the sports field about tryout practice.",
      kind: "opportunity",
      status: deadlineFor(2).state,
      priority: 76,
      deadline: deadlineFor(2),
      consequence: {
        summary: "If you miss the early signal, the practice window narrows and your sports reputation slips.",
        timingLabel: "Immediate consequence"
      },
      entities: [tryoutRumor, sportsField, sportsClub, physicalEducation],
      actions: [
        {
          ...actionCard(menuEntries(sportsField.defName, picks)[1], sportsField, picks),
          recommendationReason: "The field is where the tryout details are most likely to surface."
        },
        {
          ...actionCard(menuEntries(sportsField.defName, picks)[0], sportsField, picks),
          recommendationReason: "Practice protects the opportunity even if the rumor stays vague."
        }
      ]
    },
    {
      id: "core.goal.literature_club_social_thread",
      title: "Find A Club Rhythm",
      summary: "Club time is a low-pressure way to make school feel less anonymous.",
      kind: "social",
      status: deadlineFor(3).state,
      priority: 62,
      deadline: deadlineFor(3),
      consequence: {
        summary: "If you never settle into the club rhythm, the literature circle cools and the easy invitations fade.",
        timingLabel: "Delayed by 1 week"
      },
      entities: [literatureClub, library],
      actions: [
        {
          ...actionCard(menuEntries(literatureClub.defName, picks)[0], literatureClub, picks),
          recommendationReason: "Showing up gives the club a concrete reason to remember you."
        }
      ]
    }
  ];

  return goals
    .filter((goal) => !relatedTo || goal.entities.some((entity) => entity.defName === relatedTo))
    .sort((left, right) => right.priority - left.priority || left.title.localeCompare(right.title))
    .slice(0, limit)
    .map((goal) => ({
      id: goal.id,
      title: goal.title,
      summary: goal.summary,
      kind: goal.kind,
      status: goal.status,
      presentation: presentationForCategory(goal.kind),
      priority: goal.priority,
      links: goal.entities
        .filter((entity) => currentClock.week > 0 || !entity.tags.includes("rumor"))
        .map(uiLink),
      actions: goal.actions.filter((action) => action.isAvailable).slice(0, 4),
      deadline: goal.deadline,
      consequence: goal.consequence
    }));
}

function todayView(_request: TodayViewRequest): TodayView {
  const known = rumors().knownRumors[0];
  const choices = [
    ...menuEntries(courtyard.defName).map((entry) => actionCard(entry, courtyard)),
    ...menuEntries(library.defName).map((entry) => actionCard(entry, library)),
    ...menuEntries(aki.defName).map((entry) => actionCard(entry, aki))
  ].filter((entry) => entry.isAvailable);
  return {
    actor: uiLink(player),
    clock: currentClock,
    calendar: calendar(currentClock),
    location: uiLink(homeroom),
    resources: [
      { id: "energy", label: "Energy", value: "62", tone: "neutral" },
      { id: "stress", label: "Stress", value: "24", tone: "good" },
      { id: "math", label: "Math", value: "42", tone: "story" }
    ],
    scene: {
      title: "Today at Homeroom 1-A",
      body: [
        "You are at Homeroom 1-A. Choose how to spend the next part of your life.",
        known?.summary ?? "The courtyard has been unusually loud, and people keep glancing toward Kenji."
      ],
      links: [uiLink(homeroom), uiLink(kenji), uiLink(courtyard)]
    },
    goals: goalHooks(undefined, [], 4),
    choices: choices.slice(0, 4),
    recentChanges: [],
    suggestions: choices.slice(4, 8)
  };
}

function activityBoardView(request: ActivityBoardViewRequest): ActivityBoardView {
  const targets = [player, courtyard, library, aki, kenji, math, literatureClub];
  const cards = targets.flatMap((target) =>
    menuEntries(target.defName, request.picks).map((entry) => actionCard(entry, target, request.picks))
  );
  const grouped = new Map<string, UiActionCardView[]>();
  for (const card of cards) {
    const category = card.presentation?.categoryLabel ?? card.category ?? "Life";
    grouped.set(category, [...(grouped.get(category) ?? []), card]);
  }
  const plan = planPreview({ actorDefName: request.actorDefName, picks: request.picks });
  return {
    actor: uiLink(player),
    calendar: calendar(currentClock),
    budget: {
      total: plan.budget,
      used: plan.used,
      remaining: plan.remaining,
      isValid: plan.isValid
    },
    goals: goalHooks(undefined, request.picks, 6),
    categories: [...grouped.entries()].map(([label, actions]) => ({
      id: label.toLowerCase().replace(/\s+/g, "-"),
      label,
      presentation: actions[0]?.presentation ?? presentationForCategory(label),
      actions
    })),
    suggested: cards.filter((card) => card.isAvailable).slice(0, 5),
    errors: plan.errors.map((error) => ({ code: error.code, message: error.message }))
  };
}

function pageKindFor(entity: EntityReferenceView): EntityPageView["pageKind"] {
  if (entity.kind === "location") return "place";
  if (entity.kind === "rumor") return "rumor";
  if (entity.kind === "subject") return "subject";
  if (entity.tags.includes("club")) return "group";
  if (entity.kind === "player" || entity.kind === "student" || entity.tags.includes("staff")) return "person";
  return "generic";
}

function entityPageView(request: EntityPageViewRequest): EntityPageView {
  const panel = entityPanel({ entityDefName: request.entityDefName, actorContext: request.actorDefName, knownOnly: true });
  const entity = entities.find((item) => item.defName === panel.entity.defName) ?? player;
  const kind = pageKindFor(entity);
  const goals = goalHooks(entity.defName, [], 4);
  const actions = menuEntries(entity.defName).map((entry) => actionCard(entry, entity));
  if (kind === "rumor") {
    for (const goal of goals) {
      for (const action of goal.actions) {
        pushActionUnique(actions, action);
      }
    }
  }
  const base = {
    pageKind: kind,
    header: {
      entity: uiLink(entity),
      title: entity.displayName,
      subtitle: kind === "person" ? "Person" : kind === "place" ? "Place" : kind === "rumor" ? "Rumor" : kind,
      status: kind === "person" ? "Steady" : kind === "rumor" ? "Heat 3" : null,
      location: panel.entity.parentLocation ? uiLink(panel.entity.parentLocation) : null,
      tags: entity.tags
    },
    summary: [
      entity.defName === rumor.defName
        ? "A tense disagreement around Kenji made its way through the courtyard."
        : `${entity.displayName} is part of your known world.`
    ],
    primaryActions: actions.filter((action) => action.isAvailable).slice(0, 4),
    actionGroups: actionGroups(actions, kind),
    stats:
      kind === "rumor"
        ? [
            { id: "stat.heat", label: "Heat", value: 3, max: 10, tone: "rumor", token: token("stat.heat", "Heat", "rumor", "#b24b5d", "HT") },
            { id: "stat.credibility", label: "Credibility", value: 2, max: 10, tone: "truth", token: token("stat.credibility", "Credibility", "truth", "#66712f", "CR") }
          ]
        : kind === "person"
          ? [
              { id: "stat.energy", label: "Energy", value: 62, max: 100, tone: "body", token: token("stat.energy", "Energy", "body", "#1f8a70", "EN") },
              { id: "stat.stress", label: "Stress", value: 24, max: 100, tone: "pressure", token: token("stat.stress", "Stress", "pressure", "#a44168", "ST") }
            ]
          : [],
    traits:
      kind === "person"
        ? [{ id: "trait.story_focus", label: "Story Focus", summary: null, tone: "story", token: token("trait.story_focus", "Story Focus", "story", "#a44168", "SF") }]
        : entity.tags.includes("rumor_source")
          ? [{ id: "trait.rumor_source", label: "Rumor Source", summary: "Known signal from this page.", tone: "rumor", token: token("trait.rumor_source", "Rumor Source", "rumor", "#b24b5d", "RS") }]
          : [],
    relationshipSignals:
      kind === "person" && entity.defName !== player.defName
        ? [
            { id: "relationship.trust", label: "Trust", value: 12, direction: "Toward you", tone: "bond", token: token("relationship.trust", "Trust", "bond", "#1f8a70", "TR") },
            { id: "relationship.familiarity", label: "Familiarity", value: 18, direction: "Toward you", tone: "social", token: token("relationship.familiarity", "Familiarity", "social", "#2f7fa7", "FA") },
            { id: "relationship.respect", label: "Respect", value: 4, direction: "Toward you", tone: "standing", token: token("relationship.respect", "Respect", "standing", "#9b6a22", "RP") }
          ]
        : [],
    goals,
    actions,
    related: [panel.entity.parentLocation, ...panel.entity.children].filter(Boolean).map((item) => uiLink(item as EntityReferenceView)),
    debugAvailable: true
  } satisfies EntityPageView;
  if (kind === "person") {
    return {
      ...base,
      person: {
        relationship: entity.defName === player.defName ? null : { trust: 12, familiarity: 18, respect: 4, label: "Distant" },
        knownFacts: [
          { label: "Energy", value: "62" },
          { label: "Stress", value: "24" }
        ],
        memories: panel.entity.parentLocation ? [`You know them from around ${panel.entity.parentLocation.displayName}.`] : [],
        currentSituation: entity.defName === kenji.defName ? "Connected to Kenji's Courtyard Argument." : null
      }
    };
  }
  if (kind === "place") {
    return {
      ...base,
      place: {
        peopleHere: panel.entity.children.filter((child) => pageKindFor(child) === "person").map(uiLink),
        activities: actions.filter((action) => action.isAvailable),
        localHooks: entity.defName === courtyard.defName ? ["Rumor lead: Kenji's Courtyard Argument"] : [],
        connectedPlaces: []
      }
    };
  }
  if (kind === "rumor") {
    return {
      ...base,
      rumor: {
        heat: 3,
        credibility: 2,
        subject: uiLink(kenji),
        location: uiLink(courtyard),
        recentSpread: []
      }
    };
  }
  if (kind === "subject") {
    return {
      ...base,
      subject: {
        progress: [{ label: "Current progress", value: "42" }],
        relatedPeople: [],
        studyActions: actions.filter((action) => action.isAvailable)
      }
    };
  }
  if (kind === "group") {
    return {
      ...base,
      group: {
        members: [],
        role: null,
        currentFocus: "A known social circle in your current life."
      }
    };
  }
  return { ...base, generic: { facts: [{ label: "Known tags", value: entity.tags.join(", ") }] } };
}

function weekPlanView(request: WeekPlanViewRequest): WeekPlanView {
  const plan = planPreview({ actorDefName: request.actorDefName, picks: request.picks });
  return {
    actor: uiLink(player),
    calendar: calendar(currentClock),
    budget: {
      total: plan.budget,
      used: plan.used,
      remaining: plan.remaining,
      isValid: plan.isValid
    },
    slots: plan.entries.map((entry) => ({
      slot: entry.slot,
      title: entry.displayName,
      target: uiLink(entry.target),
      cost: `${entry.totalWeeklyCost} moment${entry.totalWeeklyCost === 1 ? "" : "s"}`,
      expectedConsequence: `Likely to move your ${entry.displayName.toLowerCase()} thread forward.`,
      travel: entry.travel?.path.map(uiLink) ?? [],
      isValid: plan.isValid
    })),
    errors: plan.errors.map((error) => ({ code: error.code, message: error.message })),
    canResolve: plan.isValid && plan.entries.length > 0
  };
}

function storyFeedView(_request: StoryFeedViewRequest): StoryFeedView {
  const knownRumors = rumors().knownRumors;
  return {
    actor: uiLink(player),
    calendar: calendar(currentClock),
    items:
      knownRumors.length > 0
        ? knownRumors.map((knownRumor) => ({
            id: knownRumor.knowledgeId,
            title: knownRumor.displayName,
            body: [knownRumor.summary ?? "You know a little about this rumor."],
            links: [knownRumor.rumor, knownRumor.subject, knownRumor.location].filter(Boolean).map((item) => uiLink(item as EntityReferenceView)),
            changes: knownRumor.heat ? [{ id: "rumor-heat", label: "Rumor heat", after: String(knownRumor.heat), tone: "story" }] : [],
            actions: menuEntries(knownRumor.rumor.defName).map((entry) => actionCard(entry, knownRumor.rumor))
          }))
        : [
            {
              id: "empty-story",
              title: "No major story yet",
              body: ["Look around, talk to people, or follow local hooks to discover what matters."],
              links: [],
              changes: [],
              actions: []
            }
          ],
    goals: goalHooks(undefined, [], 6),
    nextCursor: null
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
  if (generatedMode) {
    entries = [...entries, ...generatedPeopleEntries(), ...generatedPlaceEntries()];
  } else {
    entries = entries.filter((entry) => entry.entity.defName !== generatedStudent.defName);
  }
  if (request.tags?.length) {
    entries = entries.filter((entry) => entry.tags.some((tag) => request.tags?.includes(tag)));
  }
  if (request.kinds?.length) {
    entries = entries.filter((entry) => request.kinds?.includes(entry.entity.kind));
  }
  return { perspective: player, knownOnly: request.knownOnly ?? true, entries };
}

function directoryWords(entry: EntityDirectoryEntryView): string {
  return [
    entry.entity.defName,
    entry.entity.displayName,
    entry.entity.kind,
    ...entry.entity.tags,
    ...entry.tags,
    entry.parentLocation?.displayName ?? "",
    entry.parentLocation?.defName ?? ""
  ]
    .join(" ")
    .toLowerCase();
}

function playerDirectoryView(kind: "people" | "map", request: PlayerDirectoryViewRequest): PlayerDirectoryView {
  const query = request.query?.trim().toLowerCase() ?? "";
  const filter = request.filter || "spotlight";
  const limit = Math.min(Math.max(request.limit ?? 12, 1), 50);
  const cursor = Number.parseInt(request.cursor ?? "0", 10);
  const offset = Number.isFinite(cursor) ? cursor : 0;
  const base = directory({ actorContext: request.actorDefName, knownOnly: true }).entries.filter((entry) => {
    if (kind === "map") return entry.entity.kind === "location" || entry.tags.includes("location");
    return (
      entry.entity.kind === "player" ||
      entry.entity.kind === "student" ||
      entry.tags.includes("student") ||
      entry.tags.includes("staff") ||
      entry.tags.includes("club")
    );
  });
  const matchesFilter = (entry: EntityDirectoryEntryView, facet = filter) => {
    const words = directoryWords(entry);
    if (kind === "people") {
      if (facet === "students") return entry.entity.kind === "player" || entry.entity.kind === "student" || entry.tags.includes("student");
      if (facet === "staff") return entry.tags.includes("staff") || words.includes("staff");
      if (facet === "groups") return entry.tags.includes("club") || words.includes("club") || words.includes("group");
    }
    if (kind === "map") {
      if (facet === "school") return words.includes("school") || words.includes("class") || words.includes("library") || words.includes("field");
      if (facet === "hangouts") return words.includes("courtyard") || words.includes("cafe") || entry.tags.includes("public_place");
    }
    return true;
  };
  const searched = base.filter((entry) => !query || directoryWords(entry).includes(query));
  const filtered = searched.filter((entry) => query || matchesFilter(entry));
  const goalDefNames = new Set(goalHooks(undefined, [], 10).flatMap((goal) => goal.links.map((link) => link.defName)));
  const ranked = [...filtered].sort((left, right) => {
    const rank = (entry: EntityDirectoryEntryView) => {
      let score = entry.entity.defName.includes("Generated") ? 100 : 0;
      if (entry.entity.defName === player.defName) score -= 500;
      if (goalDefNames.has(entry.entity.defName)) score -= 160;
      if (entry.entity.defName === aki.defName || entry.entity.defName === kenji.defName) score -= 140;
      if (query && entry.entity.displayName.toLowerCase().startsWith(query)) score -= 240;
      return score;
    };
    return rank(left) - rank(right) || left.entity.displayName.localeCompare(right.entity.displayName);
  });
  const entries = ranked.slice(offset, offset + limit);
  const facetIds = kind === "people" ? ["spotlight", "students", "staff", "groups", "all"] : ["spotlight", "school", "hangouts", "all"];
  return {
    actor: uiLink(player),
    filter,
    query: request.query ?? null,
    entries,
    totalCount: ranked.length,
    hasMore: offset + entries.length < ranked.length,
    nextCursor: offset + entries.length < ranked.length ? String(offset + entries.length) : null,
    facets: facetIds.map((id) => ({
      id,
      label: id.replace(/^\w/, (letter) => letter.toUpperCase()),
      count: id === "all" || id === "spotlight" ? base.length : base.filter((entry) => matchesFilter(entry, id)).length
    })),
    spotlight: ranked.slice(0, 6)
  };
}

function generationCatalog(): GenerationCatalogView {
  return {
    namePoolCount: 3,
    profileCount: 2,
    recipeCount: 6,
    profiles: [
      {
        profileId: "core.world_profile.northbridge_generated_small",
        displayName: "Northbridge Generated Small",
        presentation: {
          tone: "generated",
          icon: "GS",
          shortLabel: "GS",
          categoryLabel: "Generated / Small",
          tagline: "A compact generated campus with enough cast density for first-week discovery.",
          details: ["Generated cast", "Generated links", "Fast smoke profile"]
        },
        scale: 1,
        defaultNameTags: ["northbridge"],
        requiredAnchors: ["Actor_Player", "Actor_Aki", "Actor_Kenji", "School_NorthbridgeHigh"],
        requiredRecipes: [
          "core.gen.student",
          "core.gen.staff",
          "core.gen.public_place",
          "core.gen.club",
          "core.gen.rumor",
          "core.gen.relationship"
        ],
        budgets: {
          students: 60,
          staff: 8,
          publicPlaces: 8,
          clubs: 6,
          rumors: 6,
          relationshipLinks: 360
        }
      },
      {
        profileId: "core.world_profile.northbridge_benchmark_1k",
        displayName: "Northbridge Benchmark 1K",
        presentation: {
          tone: "benchmark",
          icon: "1K",
          shortLabel: "1K",
          categoryLabel: "Generated / Benchmark",
          tagline: "A large benchmark world tuned for paged discovery instead of giant lists.",
          details: ["1K students", "Paged discovery", "Stress test"]
        },
        scale: 2,
        defaultNameTags: ["northbridge"],
        requiredAnchors: ["Actor_Player", "Actor_Aki", "Actor_Kenji", "School_NorthbridgeHigh"],
        requiredRecipes: ["core.gen.student", "core.gen.relationship"],
        budgets: {
          students: 1000,
          staff: 120,
          publicPlaces: 120,
          clubs: 120,
          rumors: 120,
          relationshipLinks: 5000
        }
      }
    ]
  };
}

function startProfileCatalog(): StartProfileCatalogView {
  return {
    profiles: [
      {
        profileId: "core.start.northbridge_story_seed",
        displayName: "Northbridge Story Seed",
        kind: "story",
        summary: "Hand-authored opening with the cleanest first-week story.",
        defaultActorDefName: "Actor_Player",
        presentation: {
          tone: "story",
          icon: "ST",
          shortLabel: "ST",
          categoryLabel: "Story / Small",
          sortPriority: 100,
          tagline: "Hand-authored opening with the cleanest first-week story.",
          details: ["High school skin", "Curated cast", "Best first playthrough"]
        }
      },
      ...generationCatalog().profiles.map((profile) => ({
        profileId: profile.profileId,
        displayName: profile.displayName,
        kind: "generated",
        summary: profile.presentation?.tagline ?? null,
        presentation: profile.presentation,
        generationProfileId: profile.profileId,
        generationProfile: profile
      }))
    ]
  };
}

function generatedWorldResult(request: GenerateWorldRequest): GeneratedWorldResultView {
  generatedMode = true;
  currentClock = { tick: 0, week: 0 };
  const seed = request.seed || "northbridge-001";
  const profileId = request.profileId || "core.world_profile.northbridge_generated_small";
  const profile = generationCatalog().profiles.find((item) => item.profileId === profileId) ?? generationCatalog().profiles[0];
  const savePath = request.savePath || `saves/generated_northbridge_generated_small_${seed}.json`;
  return {
    summary: summary(),
    saveSummary: {
      path: savePath,
      saveVersion: 1,
      engineVersion: "smoke",
      clock: currentClock,
      calendar: calendar(currentClock),
      activeMods: [{ modId: "core", version: "smoke" }],
      entityCount: 82
    },
    report: {
      seed,
      profileId: profile.profileId,
      profileDisplayName: profile.displayName,
      createdCounts: {
        students: 40,
        staff: 4,
        publicPlaces: 2,
        clubs: 2,
        rumors: 3,
        relationshipLinks: 300
      },
      createdEntities: [
        { defName: generatedStudent.defName, kind: "actor", recipeId: "core.gen.student" },
        { defName: "Staff_Generated_0001", kind: "actor", recipeId: "core.gen.staff" },
        { defName: "Zone_Generated_0001", kind: "place", recipeId: "core.gen.public_place" }
      ],
      skippedRecipes: [{ recipeId: "core.gen.optional_museum", reason: "optional fixture not installed" }],
      warnings: ["Smoke mode uses representative generated data."],
      errors: []
    }
  };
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

function rumors(): RumorPanelView {
  const known = currentClock.week > 0;
  return {
    actor: player,
    knownCount: known ? 1 : 0,
    unknownCount: known ? 0 : 1,
    knownRumors: known
      ? [
          {
            knowledgeId: "core.knowledge.kenji_courtyard_argument",
            displayName: "Kenji's Courtyard Argument",
            rumor,
            subject: kenji,
            location: courtyard,
            heat: 3,
            credibility: 2,
            summary: "A tense disagreement around Kenji made its way through the courtyard."
          }
        ]
      : []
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
  const roundOneRumorSpread = {
    sequence: 1,
    round: 1,
    rule_id: "core.rumor_spread.same_location",
    event_sequence: 1,
    rumor: "Rumor_Kenji_Courtyard_Argument",
    knowledge_id: "core.knowledge.kenji_courtyard_argument",
    source: "Actor_Player",
    recipient: "Actor_Kenji",
    location: "Zone_Courtyard",
    score: 34,
    reasons: [{ code: "same_location", message: "Recipient is in the event location.", score: 10 }],
    changes: [{ entity_def_name: "Actor_Kenji", component: "Knowledge", field: "kenjiCourtyardArgument", before: 0, after: 1 }],
    message: "Kenji heard about Courtyard Argument."
  };
  const aggregateUpdate = {
    sequence: 1,
    timing: "WeeklyEnd" as const,
    rule_id: "core.aggregate.population_group_weekly_mood",
    target: "PopulationGroup_CampusStudents",
    target_tier: null,
    changes: [
      { entity_def_name: "PopulationGroup_CampusStudents", component: "PopulationGroup", field: "mood", before: 0, after: 1 }
    ],
    events: [
      {
        event_type: "core.event.aggregate_background_shift",
        source: "PopulationGroup_CampusStudents",
        target: "PopulationGroup_CampusStudents",
        location: "Zone_Courtyard",
        tags: ["aggregate"],
        payload: { ruleID: "core.aggregate.population_group_weekly_mood" }
      }
    ],
    message: "Campus students settle into the week's background rhythm.",
    reasons: [{ code: "target_query", message: "Matched a population group update rule.", score: 0 }]
  };
  const simulationDetail = {
    player,
    npcCount: 19,
    plannedNpcCount: 19,
    tierCounts: { "0": 0, "1": 0, "2": 17, "3": 2 },
    assignments: [
      { actor: aki, tier: 3, isPlanned: true, score: 997, reasons: [{ code: "minimum_tier", message: "Aki is an authored anchor.", score: 800 }] },
      { actor: kenji, tier: 3, isPlanned: true, score: 991, reasons: [{ code: "player_pick_target", message: "The player targeted Kenji.", score: 900 }] }
    ],
    estimatedCandidateWorkload: 240
  };

  return {
    finalClock: { tick: 1, week: 1 },
    finalCalendar: calendar({ tick: 1, week: 1 }),
    simulationDetail,
    schedule: {
      playerPlan,
      npcPlans: [{ actor: aki, picks: [], plan: planPreview({ actorDefName: "Actor_Aki", picks: [] }), selectedCandidateScores: [], consideredCandidateCount: 8 }],
      actorPlans: [],
      roundCount: 2,
      simulationDetail
    },
    commandCount: 0,
    eventCount: 2,
    reactionCount: 1,
    rumorSpreadCount: 1,
    aggregateUpdateCount: 1,
    goalDeadlineCount: 0,
    changeCount: 3,
    outputRequestCount: 0,
    renderedTextCount: 2,
    rounds: [
      {
        round: 1,
        actorResults: [{ actor: player, source: "player", slot: 1, entry: playerPlan.entries[0], commands: [], eventLog: { events: [roundOneEvent] }, changes: [{ entity_def_name: "Actor_Player", component: "Knowledge", field: "kenjiCourtyardArgument", before: 0, after: 1 }], outputRequests: [], renderedTextLog: { renderedText: [] }, errors: [] }],
        commands: [],
        eventLog: { events: [roundOneEvent] },
        reactions: [],
        rumorSpreads: [roundOneRumorSpread],
        aggregateUpdates: [],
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
        rumorSpreads: [],
        aggregateUpdates: [aggregateUpdate],
        changes: [
          { entity_def_name: "Relationship_Player_Actor_Kenji", component: "Relationship", field: "familiarity", before: 6, after: 8 },
          { entity_def_name: "PopulationGroup_CampusStudents", component: "PopulationGroup", field: "mood", before: 0, after: 1 }
        ],
        outputRequests: [],
        renderedTextLog: { renderedText: [{ slot: 2, action_id: "core.rumor.confront_kenji_argument", template_id: "core.text.confront", variant_id: "a", text: "You ask Kenji about the courtyard argument; the answer is careful, but not empty." }] },
        errors: []
      }
    ],
    commands: [],
    eventLog: { events: [roundOneEvent, roundTwoEvent] },
    reactions: [roundTwoReaction],
    rumorSpreads: [roundOneRumorSpread],
    aggregateUpdates: [aggregateUpdate],
    goalDeadlines: [],
    changes: [
      { entity_def_name: "Actor_Player", component: "Knowledge", field: "kenjiCourtyardArgument", before: 0, after: 1 },
      { entity_def_name: "Relationship_Player_Actor_Kenji", component: "Relationship", field: "familiarity", before: 6, after: 8 },
      { entity_def_name: "PopulationGroup_CampusStudents", component: "PopulationGroup", field: "mood", before: 0, after: 1 }
    ],
    outputRequests: [],
    renderedTextLog: { renderedText: [] },
    errors: []
  };
}

export async function smokeInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (command === "load_game") {
    currentClock = { tick: 0, week: 0 };
    generatedMode = false;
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
  if (command === "people_directory_view") {
    return clone(playerDirectoryView("people", (args?.request ?? {}) as PlayerDirectoryViewRequest)) as T;
  }
  if (command === "map_directory_view") {
    return clone(playerDirectoryView("map", (args?.request ?? {}) as PlayerDirectoryViewRequest)) as T;
  }
  if (command === "action_menu") {
    const request = (args?.request ?? {}) as { targetDefName?: string };
    const target = entities.find((item) => item.defName === request.targetDefName) ?? aki;
    return clone(actionMenuView(target)) as T;
  }
  if (command === "knowledge") {
    return clone(knowledge()) as T;
  }
  if (command === "rumors") {
    return clone(rumors()) as T;
  }
  if (command === "today_view") {
    return clone(todayView((args?.request ?? {}) as TodayViewRequest)) as T;
  }
  if (command === "activity_board_view") {
    return clone(activityBoardView((args?.request ?? {}) as ActivityBoardViewRequest)) as T;
  }
  if (command === "entity_page_view") {
    return clone(entityPageView((args?.request ?? {}) as EntityPageViewRequest)) as T;
  }
  if (command === "week_plan_view") {
    return clone(weekPlanView((args?.request ?? {}) as WeekPlanViewRequest)) as T;
  }
  if (command === "story_feed_view") {
    return clone(storyFeedView((args?.request ?? {}) as StoryFeedViewRequest)) as T;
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
    return clone({ path: (args?.path as string) ?? "saves/week1.json", saveVersion: 1, engineVersion: "smoke", clock: savedClock, calendar: calendar(savedClock), activeMods: [{ modId: "core", version: "smoke" }], entityCount: 42 } satisfies SaveSummaryView) as T;
  }
  if (command === "load_save") {
    currentClock = savedClock;
    return clone(summary()) as T;
  }
  if (command === "generation_profiles") {
    return clone(generationCatalog()) as T;
  }
  if (command === "start_profiles") {
    return clone(startProfileCatalog()) as T;
  }
  if (command === "generate_world") {
    return clone(generatedWorldResult((args?.request ?? {}) as GenerateWorldRequest)) as T;
  }
  throw { code: "smoke_unknown_command", message: `No smoke response for ${command}`, details: {} };
}

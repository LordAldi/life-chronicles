import { invoke } from "@tauri-apps/api/core";
import { smokeInvoke, smokeWeekResolution } from "./smokeData";

export const isSmokeMode = import.meta.env.VITE_CHRONICLE_SMOKE === "1";

export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export interface SummaryItemView {
  id: string;
  displayName: string;
}

export interface EntityReferenceView {
  entityId?: number | null;
  defName: string;
  displayName: string;
  kind: string;
  tags: string[];
}

export interface EntityDirectoryEntryView {
  entity: EntityReferenceView;
  parentLocation?: EntityReferenceView | null;
  tags: string[];
}

export interface EntityDirectoryView {
  perspective?: EntityReferenceView | null;
  knownOnly: boolean;
  entries: EntityDirectoryEntryView[];
}

export interface PlayerDirectoryViewRequest {
  actorDefName: string;
  query?: string | null;
  filter: string;
  cursor?: string | null;
  limit?: number | null;
}

export interface DirectoryFacetView {
  id: string;
  label: string;
  count: number;
}

export interface PlayerDirectoryView {
  actor: UiEntityLinkView;
  filter: string;
  query?: string | null;
  entries: EntityDirectoryEntryView[];
  totalCount: number;
  hasMore: boolean;
  nextCursor?: string | null;
  facets: DirectoryFacetView[];
  spotlight: EntityDirectoryEntryView[];
}

export interface SaveClock {
  tick: number;
  week: number;
}

export interface GameDateView {
  year: number;
  month: number;
  day: number;
  weekday: string;
  monthName: string;
  shortMonth: string;
  label: string;
  longLabel: string;
}

export interface CalendarClockView {
  tick: number;
  week: number;
  weekNumber: number;
  weekLabel: string;
  date: GameDateView;
  rangeStart: GameDateView;
  rangeEnd: GameDateView;
  dateLabel: string;
  dateRangeLabel: string;
  termLabel: string;
  seasonLabel: string;
  schoolYearLabel: string;
  daysPerTurn: number;
}

export interface GameSummaryView {
  clock: SaveClock;
  calendar: CalendarClockView;
  configs: SummaryItemView[];
  components: SummaryItemView[];
  effects: SummaryItemView[];
  events: SummaryItemView[];
  requirements: SummaryItemView[];
  templates: SummaryItemView[];
  reactions: SummaryItemView[];
  knowledge: SummaryItemView[];
  rumorPropagation: SummaryItemView[];
  aggregateUpdates: SummaryItemView[];
  entityCount: number;
  actionCount: number;
  playableActors: EntityReferenceView[];
}

export interface ComponentInspectionView {
  componentName: string;
  data: JsonValue;
}

export interface RelationshipInspectionView {
  relationship: EntityReferenceView;
  direction: string;
  source: EntityReferenceView;
  target: EntityReferenceView;
  fields: Record<string, JsonValue>;
  tags: string[];
}

export interface LockedReason {
  code: string;
  message: string;
}

export interface ActionMenuEntryInspectionView {
  actionId: string;
  displayName: string;
  category?: string | null;
  cost: JsonValue;
  isAvailable: boolean;
  lockedReasons: LockedReason[];
}

export interface ActionMenuInspectionView {
  actor: EntityReferenceView;
  target: EntityReferenceView;
  entries: ActionMenuEntryInspectionView[];
  availableCount: number;
  lockedCount: number;
}

export interface EntityInspectionView {
  entityId: number;
  defName: string;
  displayName: string;
  kind: string;
  tags: string[];
  parentLocation?: EntityReferenceView | null;
  children: EntityReferenceView[];
  relationships: RelationshipInspectionView[];
  components: ComponentInspectionView[];
  actionMenu?: ActionMenuInspectionView | null;
}

export interface EntityPanelView {
  entity: EntityInspectionView;
  perspective?: EntityReferenceView | null;
  knownOnly: boolean;
}

export interface ActionMenuPanelView {
  actor: EntityReferenceView;
  target: EntityReferenceView;
  knownOnly: boolean;
  availableOnly: boolean;
  entries: ActionMenuEntryInspectionView[];
  availableCount: number;
  lockedCount: number;
}

export interface KnowledgeTopicView {
  knowledgeId: string;
  displayName: string;
  isKnown: boolean;
  relatedRumor?: EntityReferenceView | null;
}

export interface KnowledgePanelView {
  actor: EntityReferenceView;
  topics: KnowledgeTopicView[];
  knownCount: number;
  unknownCount: number;
}

export interface KnownRumorView {
  knowledgeId: string;
  displayName: string;
  rumor: EntityReferenceView;
  subject?: EntityReferenceView | null;
  location?: EntityReferenceView | null;
  heat?: number | null;
  credibility?: number | null;
  summary?: string | null;
}

export interface RumorPanelView {
  actor: EntityReferenceView;
  knownRumors: KnownRumorView[];
  knownCount: number;
  unknownCount: number;
}

export type UiTone = "neutral" | "good" | "warning" | "bad" | "story";

export interface UiPresentationView {
  tone?: string | null;
  icon?: string | null;
  shortLabel?: string | null;
  categoryLabel?: string | null;
  sortPriority?: number | null;
  pageSubtitle?: string | null;
  tagline?: string | null;
  details?: string[];
}

export interface UiEntityLinkView {
  defName: string;
  displayName: string;
  kind: string;
  tags: string[];
  presentation?: UiPresentationView;
}

export interface ResourceChipView {
  id: string;
  label: string;
  value: string;
  tone: UiTone;
}

export interface ChangeChipView {
  id: string;
  label: string;
  before?: string | null;
  after?: string | null;
  delta?: string | null;
  tone: UiTone;
}

export interface UiActionCardView {
  actionId: string;
  title: string;
  presentation?: UiPresentationView;
  description?: string | null;
  category?: string | null;
  target: UiEntityLinkView;
  cost: string;
  outcome?: string | null;
  isAvailable: boolean;
  lockedReason?: string | null;
  plannedCount: number;
  recommendationReason?: string | null;
  signals: ActionSignalView[];
}

export interface GoalDeadlineView {
  dueWeek: number;
  weeksRemaining: number;
  label: string;
  state: string;
}

export interface GoalConsequenceView {
  summary: string;
  timingLabel: string;
}

export interface GoalHookView {
  id: string;
  title: string;
  summary: string;
  kind: string;
  status: string;
  presentation?: UiPresentationView;
  priority: number;
  links: UiEntityLinkView[];
  actions: UiActionCardView[];
  deadline?: GoalDeadlineView | null;
  consequence?: GoalConsequenceView | null;
}

export interface TodayViewRequest {
  actorDefName: string;
}

export interface ActivityBoardViewRequest {
  actorDefName: string;
  picks: DraftPlanPick[];
}

export interface EntityPageViewRequest {
  actorDefName: string;
  entityDefName: string;
}

export interface WeekPlanViewRequest {
  actorDefName: string;
  picks: DraftPlanPick[];
}

export interface StoryFeedViewRequest {
  actorDefName: string;
  cursor?: string | null;
  limit?: number | null;
}

export interface TodaySceneView {
  title: string;
  body: string[];
  links: UiEntityLinkView[];
}

export interface TodayView {
  actor: UiEntityLinkView;
  clock: SaveClock;
  calendar: CalendarClockView;
  location?: UiEntityLinkView | null;
  resources: ResourceChipView[];
  scene: TodaySceneView;
  goals: GoalHookView[];
  choices: UiActionCardView[];
  recentChanges: ChangeChipView[];
  suggestions: UiActionCardView[];
}

export interface UiBudgetView {
  total: number;
  used: number;
  remaining: number;
  isValid: boolean;
}

export interface UiErrorView {
  code: string;
  message: string;
}

export interface ActivityCategoryView {
  id: string;
  label: string;
  presentation?: UiPresentationView;
  actions: UiActionCardView[];
}

export interface ActivityBoardView {
  actor: UiEntityLinkView;
  calendar: CalendarClockView;
  budget: UiBudgetView;
  goals: GoalHookView[];
  categories: ActivityCategoryView[];
  suggested: UiActionCardView[];
  errors: UiErrorView[];
}

export interface EntityPageHeaderView {
  entity: UiEntityLinkView;
  title: string;
  presentation?: UiPresentationView;
  subtitle?: string | null;
  status?: string | null;
  location?: UiEntityLinkView | null;
  tags: string[];
}

export interface LabelValueView {
  label: string;
  value: string;
}

export interface UiTokenView {
  id: string;
  label: string;
  tone: string;
  color: string;
  icon: string;
}

export interface ActionSignalView {
  id: string;
  label: string;
  value: number;
  displayValue: string;
  kind: string;
  tone: string;
  token: UiTokenView;
}

export interface RelationshipSummaryView {
  trust?: number | null;
  familiarity?: number | null;
  respect?: number | null;
  label: string;
}

export interface StatSignalView {
  id: string;
  label: string;
  value: number;
  max?: number | null;
  tone: string;
  token: UiTokenView;
}

export interface TraitSignalView {
  id: string;
  label: string;
  summary?: string | null;
  tone: string;
  token: UiTokenView;
}

export interface RelationshipSignalView {
  id: string;
  label: string;
  value: number;
  direction: string;
  tone: string;
  token: UiTokenView;
}

export interface EntityActionGroupView {
  id: string;
  title: string;
  summary: string;
  tone: string;
  actions: UiActionCardView[];
}

export interface PersonPageSectionView {
  relationship?: RelationshipSummaryView | null;
  knownFacts: LabelValueView[];
  memories: string[];
  currentSituation?: string | null;
}

export interface PlacePageSectionView {
  peopleHere: UiEntityLinkView[];
  activities: UiActionCardView[];
  localHooks: string[];
  connectedPlaces: UiEntityLinkView[];
}

export interface RumorPageSectionView {
  heat?: number | null;
  credibility?: number | null;
  subject?: UiEntityLinkView | null;
  location?: UiEntityLinkView | null;
  recentSpread: string[];
}

export interface GroupPageSectionView {
  members: UiEntityLinkView[];
  role?: string | null;
  currentFocus?: string | null;
}

export interface SubjectPageSectionView {
  progress: LabelValueView[];
  relatedPeople: UiEntityLinkView[];
  studyActions: UiActionCardView[];
}

export interface GenericPageSectionView {
  facts: LabelValueView[];
}

export interface EntityPageView {
  pageKind: "person" | "place" | "rumor" | "group" | "subject" | "generic" | string;
  header: EntityPageHeaderView;
  summary: string[];
  primaryActions: UiActionCardView[];
  actionGroups: EntityActionGroupView[];
  stats: StatSignalView[];
  traits: TraitSignalView[];
  relationshipSignals: RelationshipSignalView[];
  goals: GoalHookView[];
  actions: UiActionCardView[];
  related: UiEntityLinkView[];
  debugAvailable: boolean;
  person?: PersonPageSectionView | null;
  place?: PlacePageSectionView | null;
  rumor?: RumorPageSectionView | null;
  group?: GroupPageSectionView | null;
  subject?: SubjectPageSectionView | null;
  generic?: GenericPageSectionView | null;
}

export interface WeekPlanSlotView {
  slot: number;
  title: string;
  target: UiEntityLinkView;
  cost: string;
  expectedConsequence?: string | null;
  travel: UiEntityLinkView[];
  isValid: boolean;
}

export interface WeekPlanView {
  actor: UiEntityLinkView;
  calendar: CalendarClockView;
  budget: UiBudgetView;
  slots: WeekPlanSlotView[];
  errors: UiErrorView[];
  canResolve: boolean;
}

export interface StoryFeedItemView {
  id: string;
  title: string;
  body: string[];
  links: UiEntityLinkView[];
  changes: ChangeChipView[];
  actions: UiActionCardView[];
}

export interface StoryFeedView {
  actor: UiEntityLinkView;
  calendar: CalendarClockView;
  items: StoryFeedItemView[];
  goals: GoalHookView[];
  nextCursor?: string | null;
}

export interface PlanPickInput {
  action_id: string;
  target_def_name: string;
}

export interface DraftPlanPick {
  actionId: string;
  targetDefName: string;
}

export interface TravelReportView {
  from: EntityReferenceView;
  to: EntityReferenceView;
  path: EntityReferenceView[];
  weeklyActionCost: number;
}

export interface WeeklyPlanEntryReportView {
  slot: number;
  actionId: string;
  displayName: string;
  target: EntityReferenceView;
  weeklyActionCost: number;
  actionWeeklyCost: number;
  travelWeeklyCost: number;
  totalWeeklyCost: number;
  travel?: TravelReportView | null;
}

export interface ApiErrorView {
  code: string;
  message: string;
  details: JsonValue;
}

export interface WeeklyPlanReportView {
  actor: EntityReferenceView;
  budget: number;
  used: number;
  remaining: number;
  isValid: boolean;
  entries: WeeklyPlanEntryReportView[];
  errors: ApiErrorView[];
}

export interface NpcPlanSelectionView {
  slot: number;
  action_id: string;
  display_name: string;
  target_def_name: string;
  target_name: string;
  score: number;
  total_weekly_cost: number;
}

export interface NpcPlanReportView {
  actor: EntityReferenceView;
  picks: PlanPickInput[];
  plan: WeeklyPlanReportView;
  selectedCandidateScores: NpcPlanSelectionView[];
  consideredCandidateCount?: number | null;
  providerDiagnostics?: Array<{ actionId: string; source: string; candidateCount: number }>;
}

export interface SimulationDetailReasonView {
  code: string;
  message: string;
  score: number;
}

export interface SimulationDetailAssignmentView {
  actor: EntityReferenceView;
  tier: number;
  isPlanned: boolean;
  score: number;
  reasons: SimulationDetailReasonView[];
}

export interface SimulationDetailReportView {
  player: EntityReferenceView;
  npcCount: number;
  plannedNpcCount: number;
  tierCounts: Record<string, number>;
  assignments: SimulationDetailAssignmentView[];
  estimatedCandidateWorkload: number;
}

export type ScheduledPlanSource = "player" | "npc";

export interface ScheduledActorPlanReportView {
  actor: EntityReferenceView;
  source: ScheduledPlanSource;
  picks: PlanPickInput[];
  plan: WeeklyPlanReportView;
  selectedCandidateScores: NpcPlanSelectionView[];
}

export interface WeeklyScheduleReportView {
  playerPlan: WeeklyPlanReportView;
  npcPlans: NpcPlanReportView[];
  actorPlans: ScheduledActorPlanReportView[];
  roundCount: number;
  simulationDetail: SimulationDetailReportView;
}

export interface EngineCommandView {
  type: string;
  [key: string]: JsonValue;
}

export interface StateChangeView {
  entity_def_name: string;
  component: string;
  field: string;
  before: JsonValue;
  after: JsonValue;
}

export interface EventRecordView {
  sequence: number;
  slot: number;
  action_id: string;
  event_type: string;
  source: string;
  target: string;
  location: string;
  tags: string[];
  payload: JsonValue;
}

export interface OutputRequestView {
  slot: number;
  action_id: string;
  template_id: string;
  bindings: Record<string, string>;
  audience: string;
}

export interface RenderedTextView {
  slot: number;
  action_id: string;
  template_id: string;
  variant_id: string;
  text: string;
}

export interface EventLogView {
  events: EventRecordView[];
}

export interface RenderedTextLogView {
  renderedText: RenderedTextView[];
}

export interface ReactionRecordView {
  sequence: number;
  round: number;
  timing: "sameRoundPost" | "nextRoundStart";
  reaction_id: string;
  event_sequence: number;
  observer_def_name: string;
  source_def_name: string;
  target_def_name: string;
  commands: EngineCommandView[];
  changes: StateChangeView[];
  errors: JsonValue[];
}

export interface RumorSpreadReasonView {
  code: string;
  message: string;
  score: number;
}

export interface RumorSpreadRecordView {
  sequence: number;
  round: number;
  rule_id: string;
  event_sequence?: number | null;
  rumor?: string | null;
  knowledge_id?: string | null;
  source?: string | null;
  recipient?: string | null;
  location?: string | null;
  score: number;
  reasons: RumorSpreadReasonView[];
  changes: StateChangeView[];
  message: string;
}

export interface AggregateUpdateReasonView {
  code: string;
  message: string;
  score: number;
}

export interface AggregateEventRecordView {
  event_type: string;
  source: string;
  target: string;
  location: string;
  tags: string[];
  payload: JsonValue;
}

export interface AggregateUpdateRecordView {
  sequence: number;
  timing: "weeklyEnd" | "WeeklyEnd";
  rule_id: string;
  target: string;
  target_tier?: number | null;
  changes: StateChangeView[];
  events: AggregateEventRecordView[];
  message: string;
  reasons: AggregateUpdateReasonView[];
}

export interface ActorRoundReportView {
  actor: EntityReferenceView;
  source: ScheduledPlanSource;
  slot: number;
  entry: WeeklyPlanEntryReportView;
  commands: EngineCommandView[];
  eventLog: EventLogView;
  changes: StateChangeView[];
  outputRequests: OutputRequestView[];
  renderedTextLog: RenderedTextLogView;
  errors: ApiErrorView[];
}

export interface RoundResolutionReportView {
  round: number;
  actorResults: ActorRoundReportView[];
  commands: EngineCommandView[];
  eventLog: EventLogView;
  reactions: ReactionRecordView[];
  rumorSpreads: RumorSpreadRecordView[];
  aggregateUpdates: AggregateUpdateRecordView[];
  changes: StateChangeView[];
  outputRequests: OutputRequestView[];
  renderedTextLog: RenderedTextLogView;
  errors: ApiErrorView[];
}

export interface GoalDeadlineResolutionView {
  goalId: string;
  actorDefName: string;
  title: string;
  dueWeek: number;
  status: string;
  message: string;
  summary: string;
  commands: EngineCommandView[];
  events: EventRecordView[];
  changes: StateChangeView[];
  outputRequests: OutputRequestView[];
  renderedText: RenderedTextView[];
  errors: ApiErrorView[];
}

export interface WeekResolutionReportView {
  schedule: WeeklyScheduleReportView;
  simulationDetail: SimulationDetailReportView;
  rounds: RoundResolutionReportView[];
  commandCount: number;
  eventCount: number;
  reactionCount: number;
  rumorSpreadCount: number;
  aggregateUpdateCount: number;
  goalDeadlineCount: number;
  changeCount: number;
  outputRequestCount: number;
  renderedTextCount: number;
  commands: EngineCommandView[];
  eventLog: EventLogView;
  reactions: ReactionRecordView[];
  rumorSpreads: RumorSpreadRecordView[];
  aggregateUpdates: AggregateUpdateRecordView[];
  goalDeadlines: GoalDeadlineResolutionView[];
  changes: StateChangeView[];
  outputRequests: OutputRequestView[];
  renderedTextLog: RenderedTextLogView;
  errors: ApiErrorView[];
  finalClock: SaveClock;
  finalCalendar: CalendarClockView;
}

export interface EntityPanelRequest {
  entityDefName: string;
  actorContext?: string;
  knownOnly?: boolean;
}

export interface EntityDirectoryRequest {
  actorContext?: string;
  knownOnly?: boolean;
  tags?: string[];
  kinds?: string[];
}

export interface ActionMenuRequest {
  actorDefName: string;
  targetDefName: string;
  knownOnly?: boolean;
  availableOnly?: boolean;
}

export interface KnowledgeRequest {
  actorDefName: string;
}

export interface RumorPanelRequest {
  actorDefName: string;
}

export interface PlanPreviewRequest {
  actorDefName: string;
  picks: DraftPlanPick[];
}

export interface PlanActionMenuRequest {
  actorDefName: string;
  targetDefName: string;
  priorPicks: DraftPlanPick[];
  knownOnly?: boolean;
  availableOnly?: boolean;
}

export interface NpcPlanRequest {
  actorDefName?: string;
  activeOnly?: boolean;
  actorContext?: string;
  picks?: DraftPlanPick[];
  showCandidates?: boolean;
}

export interface ResolveWeekRequest {
  actorDefName: string;
  picks: DraftPlanPick[];
}

export type ResolveWeekProgressPhase =
  | "queued"
  | "validatingPlan"
  | "selectingSimulationDetail"
  | "planningNpcs"
  | "resolvingRound"
  | "finalizing";

export interface ResolveWeekProgressEvent {
  jobId: string;
  phase: ResolveWeekProgressPhase;
  message: string;
  current?: number;
  total?: number;
}

export interface ResolveWeekFinishedEvent {
  jobId: string;
}

export interface ResolveWeekFailedEvent {
  jobId: string;
  error: ApiErrorView;
}

export interface ResolveWeekJobStartedView {
  jobId: string;
}

export interface SaveSummaryView {
  path?: string;
  saveVersion: number;
  engineVersion: string;
  clock: SaveClock;
  calendar: CalendarClockView;
  activeMods: Array<{ modId: string; version: string }>;
  entityCount: number;
}

export interface GenerationProfileSummaryView {
  profileId: string;
  displayName: string;
  presentation?: UiPresentationView;
  scale?: number | null;
  budgets: Record<string, number>;
  requiredAnchors: string[];
  requiredRecipes: string[];
  defaultNameTags: string[];
}

export interface GenerationCatalogView {
  namePoolCount: number;
  profileCount: number;
  recipeCount: number;
  profiles: GenerationProfileSummaryView[];
}

export interface StartProfileView {
  profileId: string;
  displayName: string;
  kind: "story" | "generated" | string;
  summary?: string | null;
  presentation?: UiPresentationView;
  defaultActorDefName?: string | null;
  loadDataRoot?: string | null;
  generationProfileId?: string | null;
  generationProfile?: GenerationProfileSummaryView | null;
}

export interface StartProfileCatalogView {
  profiles: StartProfileView[];
}

export interface GeneratedEntityReference {
  defName: string;
  kind: string;
  recipeId: string;
}

export interface GenerationSkippedRecipe {
  recipeId: string;
  reason: string;
}

export interface GenerationReport {
  seed: string;
  profileId: string;
  profileDisplayName: string;
  createdCounts: Record<string, number>;
  createdEntities: GeneratedEntityReference[];
  skippedRecipes: GenerationSkippedRecipe[];
  warnings: string[];
  errors: string[];
}

export interface GenerateWorldRequest {
  profileId: string;
  seed: string;
  savePath?: string;
  dataRoot?: string;
  generationModRoots?: string[];
}

export interface GeneratedWorldResultView {
  summary: GameSummaryView;
  saveSummary: SaveSummaryView;
  report: GenerationReport;
}

export type GenerateWorldProgressPhase =
  | "queued"
  | "loadingCatalog"
  | "loadingCore"
  | "validatingProfile"
  | "generatingRecipes"
  | "saving"
  | "finalizing";

export interface GenerateWorldProgressEvent {
  jobId: string;
  phase: GenerateWorldProgressPhase;
  message: string;
  current?: number;
  total?: number;
}

export interface GenerateWorldFinishedEvent {
  jobId: string;
}

export interface GenerateWorldFailedEvent {
  jobId: string;
  error: ApiErrorView;
}

export interface GenerateWorldJobStartedView {
  jobId: string;
}

export function loadGame(dataRoot?: string): Promise<GameSummaryView> {
  if (isSmokeMode) {
    return smokeInvoke("load_game", { dataRoot });
  }
  return invoke("load_game", { dataRoot });
}

export function gameSummary(): Promise<GameSummaryView> {
  if (isSmokeMode) {
    return smokeInvoke("game_summary");
  }
  return invoke("game_summary");
}

export function entityPanel(request: EntityPanelRequest): Promise<EntityPanelView> {
  if (isSmokeMode) {
    return smokeInvoke("entity_panel", { request });
  }
  return invoke("entity_panel", { request });
}

export function entityDirectory(request: EntityDirectoryRequest): Promise<EntityDirectoryView> {
  if (isSmokeMode) {
    return smokeInvoke("entity_directory", { request });
  }
  return invoke("entity_directory", { request });
}

export function peopleDirectoryView(
  request: PlayerDirectoryViewRequest
): Promise<PlayerDirectoryView> {
  if (isSmokeMode) {
    return smokeInvoke("people_directory_view", { request });
  }
  return invoke("people_directory_view", { request });
}

export function mapDirectoryView(
  request: PlayerDirectoryViewRequest
): Promise<PlayerDirectoryView> {
  if (isSmokeMode) {
    return smokeInvoke("map_directory_view", { request });
  }
  return invoke("map_directory_view", { request });
}

export function actionMenu(request: ActionMenuRequest): Promise<ActionMenuPanelView> {
  if (isSmokeMode) {
    return smokeInvoke("action_menu", { request });
  }
  return invoke("action_menu", { request });
}

export function knowledge(request: KnowledgeRequest): Promise<KnowledgePanelView> {
  if (isSmokeMode) {
    return smokeInvoke("knowledge", { request });
  }
  return invoke("knowledge", { request });
}

export function rumors(request: RumorPanelRequest): Promise<RumorPanelView> {
  if (isSmokeMode) {
    return smokeInvoke("rumors", { request });
  }
  return invoke("rumors", { request });
}

export function todayView(request: TodayViewRequest): Promise<TodayView> {
  if (isSmokeMode) {
    return smokeInvoke("today_view", { request });
  }
  return invoke("today_view", { request });
}

export function activityBoardView(request: ActivityBoardViewRequest): Promise<ActivityBoardView> {
  if (isSmokeMode) {
    return smokeInvoke("activity_board_view", {
      request: {
        actorDefName: request.actorDefName,
        picks: toPlanPickInputs(request.picks)
      }
    });
  }
  return invoke("activity_board_view", {
    request: {
      actorDefName: request.actorDefName,
      picks: toPlanPickInputs(request.picks)
    }
  });
}

export function entityPageView(request: EntityPageViewRequest): Promise<EntityPageView> {
  if (isSmokeMode) {
    return smokeInvoke("entity_page_view", { request });
  }
  return invoke("entity_page_view", { request });
}

export function weekPlanView(request: WeekPlanViewRequest): Promise<WeekPlanView> {
  if (isSmokeMode) {
    return smokeInvoke("week_plan_view", {
      request: {
        actorDefName: request.actorDefName,
        picks: toPlanPickInputs(request.picks)
      }
    });
  }
  return invoke("week_plan_view", {
    request: {
      actorDefName: request.actorDefName,
      picks: toPlanPickInputs(request.picks)
    }
  });
}

export function storyFeedView(request: StoryFeedViewRequest): Promise<StoryFeedView> {
  if (isSmokeMode) {
    return smokeInvoke("story_feed_view", { request });
  }
  return invoke("story_feed_view", { request });
}

function toPlanPickInput(pick: DraftPlanPick): PlanPickInput {
  return {
    action_id: pick.actionId,
    target_def_name: pick.targetDefName
  };
}

function toPlanPickInputs(picks: DraftPlanPick[]): PlanPickInput[] {
  return picks.map(toPlanPickInput);
}

export function planPreview(request: PlanPreviewRequest): Promise<WeeklyPlanReportView> {
  if (isSmokeMode) {
    return smokeInvoke("plan_preview", {
      request: {
        actorDefName: request.actorDefName,
        picks: toPlanPickInputs(request.picks)
      }
    });
  }
  return invoke("plan_preview", {
    request: {
      actorDefName: request.actorDefName,
      picks: toPlanPickInputs(request.picks)
    }
  });
}

export function planActionMenu(request: PlanActionMenuRequest): Promise<ActionMenuPanelView> {
  if (isSmokeMode) {
    return smokeInvoke("plan_action_menu", {
      request: {
        actorDefName: request.actorDefName,
        targetDefName: request.targetDefName,
        priorPicks: toPlanPickInputs(request.priorPicks),
        knownOnly: request.knownOnly ?? false,
        availableOnly: request.availableOnly ?? false
      }
    });
  }
  return invoke("plan_action_menu", {
    request: {
      actorDefName: request.actorDefName,
      targetDefName: request.targetDefName,
      priorPicks: toPlanPickInputs(request.priorPicks),
      knownOnly: request.knownOnly ?? false,
      availableOnly: request.availableOnly ?? false
    }
  });
}

export function npcPlans(request: NpcPlanRequest): Promise<NpcPlanReportView[]> {
  if (isSmokeMode) {
    return smokeInvoke("npc_plans", { request });
  }
  return invoke("npc_plans", { request });
}

export function resolveWeek(request: ResolveWeekRequest): Promise<WeekResolutionReportView> {
  if (isSmokeMode) {
    return smokeInvoke("resolve_week", {
      request: {
        actorDefName: request.actorDefName,
        picks: toPlanPickInputs(request.picks)
      }
    });
  }
  return invoke("resolve_week", {
    request: {
      actorDefName: request.actorDefName,
      picks: toPlanPickInputs(request.picks)
    }
  });
}

export function startResolveWeek(request: ResolveWeekRequest): Promise<ResolveWeekJobStartedView> {
  return invoke("start_resolve_week", {
    request: {
      actorDefName: request.actorDefName,
      picks: toPlanPickInputs(request.picks)
    }
  });
}

export function resolveWeekJobResult(jobId: string): Promise<WeekResolutionReportView> {
  return invoke("resolve_week_job_result", { jobId });
}

export function saveGame(path: string): Promise<SaveSummaryView> {
  if (isSmokeMode) {
    return smokeInvoke("save_game", { path });
  }
  return invoke("save_game", { path });
}

export function loadSave(savePath: string, dataRoot?: string): Promise<GameSummaryView> {
  if (isSmokeMode) {
    return smokeInvoke("load_save", { savePath, dataRoot });
  }
  return invoke("load_save", { savePath, dataRoot });
}

export function generationProfiles(
  dataRoot?: string,
  generationModRoots?: string[]
): Promise<GenerationCatalogView> {
  if (isSmokeMode) {
    return smokeInvoke("generation_profiles", { dataRoot, generationModRoots });
  }
  return invoke("generation_profiles", { dataRoot, generationModRoots });
}

export function startProfiles(
  dataRoot?: string,
  generationModRoots?: string[]
): Promise<StartProfileCatalogView> {
  if (isSmokeMode) {
    return smokeInvoke("start_profiles", { dataRoot, generationModRoots });
  }
  return invoke("start_profiles", { dataRoot, generationModRoots });
}

export function generateWorld(request: GenerateWorldRequest): Promise<GeneratedWorldResultView> {
  if (isSmokeMode) {
    return smokeInvoke("generate_world", { request });
  }
  return invoke("generate_world", { request });
}

export function startGenerateWorld(request: GenerateWorldRequest): Promise<GenerateWorldJobStartedView> {
  return invoke("start_generate_world", { request });
}

export function generateWorldJobResult(jobId: string): Promise<GeneratedWorldResultView> {
  return invoke("generate_world_job_result", { jobId });
}

export function smokeInitialResolution(): WeekResolutionReportView | null {
  return isSmokeMode ? smokeWeekResolution() : null;
}

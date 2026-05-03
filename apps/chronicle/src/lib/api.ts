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

export interface SaveClock {
  tick: number;
  week: number;
}

export interface GameSummaryView {
  clock: SaveClock;
  configs: SummaryItemView[];
  components: SummaryItemView[];
  effects: SummaryItemView[];
  events: SummaryItemView[];
  requirements: SummaryItemView[];
  templates: SummaryItemView[];
  reactions: SummaryItemView[];
  knowledge: SummaryItemView[];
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
  changes: StateChangeView[];
  outputRequests: OutputRequestView[];
  renderedTextLog: RenderedTextLogView;
  errors: ApiErrorView[];
}

export interface WeekResolutionReportView {
  schedule: WeeklyScheduleReportView;
  rounds: RoundResolutionReportView[];
  commands: EngineCommandView[];
  eventLog: EventLogView;
  reactions: ReactionRecordView[];
  changes: StateChangeView[];
  outputRequests: OutputRequestView[];
  renderedTextLog: RenderedTextLogView;
  errors: ApiErrorView[];
  finalClock: SaveClock;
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
  showCandidates?: boolean;
}

export interface ResolveWeekRequest {
  actorDefName: string;
  picks: DraftPlanPick[];
}

export interface SaveSummaryView {
  path?: string;
  saveVersion: number;
  engineVersion: string;
  clock: SaveClock;
  activeMods: Array<{ modId: string; version: string }>;
  entityCount: number;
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

export function smokeInitialResolution(): WeekResolutionReportView | null {
  return isSmokeMode ? smokeWeekResolution() : null;
}

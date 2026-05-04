import type {
  GoalHookView,
  StartProfileView,
  UiActionCardView,
  UiEntityLinkView
} from "./api";

export const navItems = ["Today", "Me", "People", "Map", "Plan", "Story", "Options"] as const;
export type NavScreen = (typeof navItems)[number];

export type PeopleFilter = "spotlight" | "students" | "staff" | "groups" | "all";
export type MapFilter = "spotlight" | "school" | "hangouts" | "all";

export type StartProfile = {
  id: string;
  displayName: string;
  kind: "story" | "generated";
  icon: string;
  tone: string;
  tagline: string;
  meta: string;
  details: string[];
  summary?: string | null;
  defaultActorDefName?: string | null;
  loadDataRoot?: string | null;
  generationProfileId?: string | null;
  source: StartProfileView;
};

export const directoryPageSize = 12;

export const firstLoop = [
  { code: "01", title: "Scene", detail: "Read the pressure in front of you." },
  { code: "02", title: "Move", detail: "Pick a moment worth spending." },
  { code: "03", title: "Week", detail: "Lock the plan when it has shape." },
  { code: "04", title: "Fallout", detail: "Watch the world answer back." }
];

export const loadingBeats = ["Scene", "Cast", "Hooks", "Choices"];

export const peopleFilters: Array<{ id: PeopleFilter; label: string; detail: string }> = [
  { id: "spotlight", label: "Spotlight", detail: "Closest leads" },
  { id: "students", label: "Students", detail: "Classmates" },
  { id: "staff", label: "Staff", detail: "Adults" },
  { id: "groups", label: "Groups", detail: "Clubs" },
  { id: "all", label: "All", detail: "Full cast" }
];

export const mapFilters: Array<{ id: MapFilter; label: string; detail: string }> = [
  { id: "spotlight", label: "Spotlight", detail: "Useful places" },
  { id: "school", label: "School", detail: "Campus" },
  { id: "hangouts", label: "Hangouts", detail: "Social spots" },
  { id: "all", label: "All", detail: "Full map" }
];

export const navMeta: Record<NavScreen, { code: string; detail: string }> = {
  Today: { code: "TD", detail: "Scene" },
  Me: { code: "ME", detail: "Sheet" },
  People: { code: "PO", detail: "Cast" },
  Map: { code: "MP", detail: "Places" },
  Plan: { code: "PL", detail: "Week" },
  Story: { code: "ST", detail: "Log" },
  Options: { code: "OP", detail: "System" }
};

export function readableDef(defName: string): string {
  return defName
    .replace(/^(Actor|Zone|Subject|Rumor|Club|Staff|Relationship|PopulationGroup)_/, "")
    .replace(/[_.-]+/g, " ");
}

export function label(value: string): string {
  return value
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .replace(/[_.-]+/g, " ")
    .replace(/\b\w/g, (letter) => letter.toUpperCase());
}

export function actionCode(action: UiActionCardView): string {
  const source =
    action.presentation?.shortLabel ||
    action.presentation?.icon ||
    action.presentation?.categoryLabel ||
    action.category ||
    action.title ||
    "Life";
  return label(source).slice(0, 2).toUpperCase();
}

export function actionTone(action: UiActionCardView): string {
  if (action.presentation?.tone) return action.presentation.tone;
  const source = `${action.category ?? ""} ${action.actionId}`.toLowerCase();
  if (source.includes("rumor")) return "rumor";
  if (source.includes("social")) return "social";
  if (source.includes("academic") || source.includes("school")) return "mind";
  if (source.includes("sport") || source.includes("self") || source.includes("rest")) return "body";
  return "life";
}

export function entityCode(entity: UiEntityLinkView): string {
  const source = entity.presentation?.shortLabel || entity.presentation?.icon || entity.kind || "Entity";
  return label(source).slice(0, 2).toUpperCase();
}

export function resourcePercent(value: string): number {
  const match = value.match(/-?\d+/);
  const parsed = match ? Number(match[0]) : 50;
  return Math.max(0, Math.min(100, Number.isFinite(parsed) ? parsed : 50));
}

export function statPercent(value: number | null | undefined): number {
  if (value === null || value === undefined) return 50;
  return Math.max(0, Math.min(100, value));
}

export function meterStyle(percent: number): string {
  return `--meter:${percent}%`;
}

export function momentSlots(total: number): number[] {
  return Array.from({ length: Math.max(0, total) }, (_, index) => index);
}

export function revealedSummary(visible: number, total: number): string {
  if (total === 0) return "No leads";
  return `${Math.min(visible, total)} / ${total}`;
}

export function goalTone(goal: GoalHookView): string {
  if (goal.presentation?.tone) return goal.presentation.tone;
  const source = `${goal.kind} ${goal.status}`.toLowerCase();
  if (source.includes("complete")) return "complete";
  if (source.includes("failed") || source.includes("overdue") || source.includes("duenow")) return "opportunity";
  if (source.includes("rumor")) return "rumor";
  if (source.includes("relationship") || source.includes("social")) return "social";
  if (source.includes("opportunity")) return "opportunity";
  return "life";
}

export function goalDeadlineLabel(goal: GoalHookView): string | null {
  return goal.deadline?.label ?? null;
}

export function goalConsequenceText(goal: GoalHookView): string | null {
  if (!goal.consequence) return null;
  return `${goal.consequence.summary} ${goal.consequence.timingLabel}.`;
}

export function actionLinkedToGoal(goals: GoalHookView[], action: UiActionCardView): boolean {
  return goals.some((goal) =>
    goal.actions.some(
      (goalAction) =>
        goalAction.actionId === action.actionId &&
        goalAction.target.defName === action.target.defName
    )
  );
}

export function startProfileFromView(profile: StartProfileView): StartProfile {
  const budgets = Object.entries(profile.generationProfile?.budgets ?? {})
    .slice(0, 3)
    .map(([key, value]) => `${label(key)} ${value}`);
  const details = profile.presentation?.details?.filter(Boolean) ?? [];
  const kind = profile.kind === "generated" ? "generated" : "story";
  return {
    id: profile.profileId,
    displayName: profile.displayName,
    kind,
    icon: profile.presentation?.shortLabel || profile.presentation?.icon || (kind === "story" ? "ST" : "GN"),
    tone: profile.presentation?.tone || kind,
    tagline: profile.presentation?.tagline || profile.summary || profile.displayName,
    meta:
      profile.presentation?.categoryLabel ||
      (kind === "generated"
        ? `Generated / Scale ${profile.generationProfile?.scale ?? 1}`
        : "Story"),
    details:
      details.length > 0
        ? details
        : budgets.length > 0
          ? budgets
          : kind === "generated"
            ? ["Generated cast", "Generated links"]
            : ["Authored start"],
    summary: profile.summary,
    defaultActorDefName: profile.defaultActorDefName,
    loadDataRoot: profile.loadDataRoot,
    generationProfileId: profile.generationProfileId,
    source: profile
  };
}

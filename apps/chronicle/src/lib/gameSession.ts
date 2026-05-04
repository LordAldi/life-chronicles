import { get, writable, type Writable } from "svelte/store";
import {
  gameSummary,
  loadGame,
  loadSave,
  resolveWeek,
  saveGame,
  type DraftPlanPick,
  type EntityReferenceView,
  type GameSummaryView,
  type UiActionCardView,
  type WeekResolutionReportView
} from "./api";
import { actionTone, label, readableDef } from "./gameUi";
import { navigateToRoute } from "./routes";

export type OutcomeSummary = {
  title: string;
  body: string[];
  changes: Array<{ label: string; value: string; tone: string }>;
  dateLabel?: string;
  weekLabel?: string;
};

export type PlannedMoment = {
  id: string;
  actionId: string;
  targetDefName: string;
  title: string;
  targetDisplayName: string;
  cost: string;
  outcome?: string | null;
  tone: string;
};

export type ActionFeedback = PlannedMoment & {
  sequence: number;
};

export type GameSessionState = {
  summary: GameSummaryView;
  activeActor: EntityReferenceView;
  draftPicks: DraftPlanPick[];
  plannedMoments: PlannedMoment[];
  actionFeedback: ActionFeedback | null;
  shellLoading: boolean;
  resolving: boolean;
  error: string | null;
  message: string | null;
  showFirstLoop: boolean;
  lastOutcome: OutcomeSummary | null;
  debugMode: boolean;
  savePath: string;
  loadPath: string;
  saveMessage: string | null;
};

export type GameSession = {
  state: Writable<GameSessionState>;
  actorDefName: () => string;
  setError: (error: string | null) => void;
  clearMessage: () => void;
  dismissFirstLoop: () => void;
  setDebugMode: (value: boolean) => void;
  setSavePath: (path: string) => void;
  setLoadPath: (path: string) => void;
  addAction: (action: UiActionCardView) => Promise<void>;
  removePick: (index: number) => Promise<void>;
  movePick: (index: number, delta: -1 | 1) => Promise<void>;
  resolveDraft: () => Promise<void>;
  reloadGame: () => Promise<void>;
  saveCurrentGame: () => Promise<void>;
  loadExistingSave: () => Promise<void>;
};

export function defaultSavePath(summary: GameSummaryView | null): string {
  return `saves/week${summary?.calendar.weekNumber ?? (summary?.clock.week ?? 0) + 1}.json`;
}

function errorMessage(value: unknown): string {
  const apiError = value as { code?: string; message?: string };
  return apiError?.message
    ? `${apiError.code ?? "error"}: ${apiError.message}`
    : value instanceof Error
      ? value.message
      : String(value);
}

function summarizeOutcome(report: WeekResolutionReportView): OutcomeSummary {
  const deadlineBody = report.goalDeadlines.map((deadline) => deadline.message);
  const body = [
    ...deadlineBody,
    ...report.rounds
    .flatMap((round) => round.renderedTextLog.renderedText.map((line) => line.text))
  ].slice(0, 4);
  const deadlineChanges = report.goalDeadlines.slice(0, 3).map((deadline) => ({
    label: deadline.title,
    value: deadline.status === "failed" ? "Fallout applied" : "Deadline missed",
    tone: deadline.status === "failed" ? "bad" : "warning"
  }));
  const changes = [
    ...deadlineChanges,
    ...report.changes.slice(0, 6).map((change) => {
    const changeLabel =
      change.component === "Knowledge"
        ? `${readableDef(change.entity_def_name)} learned something`
        : `${readableDef(change.entity_def_name)} ${label(change.field)}`;
    return {
      label: changeLabel,
      value: `${String(change.before)} -> ${String(change.after)}`,
      tone: "story"
    };
  })
  ].slice(0, 6);
  return {
    title: `${report.finalCalendar.weekLabel} begins`,
    body: body.length > 0 ? body : ["The week moved forward, and the world adjusted around you."],
    changes,
    dateLabel: report.finalCalendar.dateLabel,
    weekLabel: report.finalCalendar.weekLabel
  };
}

export function createGameSession(options: {
  initialSummary: GameSummaryView;
  initialActiveActor: EntityReferenceView;
  initialShowFirstLoop: boolean;
}): GameSession {
  const state = writable<GameSessionState>({
    summary: options.initialSummary,
    activeActor: options.initialActiveActor,
    draftPicks: [],
    plannedMoments: [],
    actionFeedback: null,
    shellLoading: false,
    resolving: false,
    error: null,
    message: null,
    showFirstLoop: options.initialShowFirstLoop,
    lastOutcome: null,
    debugMode:
      typeof localStorage !== "undefined" && localStorage.getItem("chronicle.debugMode") === "1",
    savePath: defaultSavePath(options.initialSummary),
    loadPath: "saves/week1.json",
    saveMessage: null
  });

  function actorDefName(): string {
    return get(state).activeActor.defName;
  }

  function setError(error: string | null) {
    state.update((current) => ({ ...current, error }));
  }

  function clearMessage() {
    state.update((current) => ({ ...current, message: null }));
  }

  function dismissFirstLoop() {
    state.update((current) => ({ ...current, showFirstLoop: false }));
  }

  function setDebugMode(value: boolean) {
    localStorage.setItem("chronicle.debugMode", value ? "1" : "0");
    state.update((current) => ({ ...current, debugMode: value }));
  }

  function setSavePath(path: string) {
    state.update((current) => ({ ...current, savePath: path }));
  }

  function setLoadPath(path: string) {
    state.update((current) => ({ ...current, loadPath: path }));
  }

  async function addAction(action: UiActionCardView) {
    if (!action.isAvailable) return;
    const sequence = Date.now();
    const plannedMoment: PlannedMoment = {
      id: `${action.actionId}:${action.target.defName}:${sequence}`,
      actionId: action.actionId,
      targetDefName: action.target.defName,
      title: action.title,
      targetDisplayName: action.target.displayName,
      cost: action.cost,
      outcome: action.outcome,
      tone: actionTone(action)
    };
    state.update((current) => ({
      ...current,
      draftPicks: [
        ...current.draftPicks,
        {
          actionId: action.actionId,
          targetDefName: action.target.defName
        }
      ],
      plannedMoments: [...current.plannedMoments, plannedMoment],
      actionFeedback: { ...plannedMoment, sequence },
      message: `Planned ${action.title} with ${action.target.displayName}.`
    }));
    window.setTimeout(() => {
      state.update((current) =>
        current.actionFeedback?.sequence === sequence
          ? { ...current, actionFeedback: null }
          : current
      );
    }, 2800);
  }

  async function removePick(index: number) {
    state.update((current) => ({
      ...current,
      draftPicks: current.draftPicks.filter((_, itemIndex) => itemIndex !== index),
      plannedMoments: current.plannedMoments.filter((_, itemIndex) => itemIndex !== index)
    }));
  }

  async function movePick(index: number, delta: -1 | 1) {
    state.update((current) => {
      const nextIndex = index + delta;
      if (nextIndex < 0 || nextIndex >= current.draftPicks.length) return current;
      const draftPicks = [...current.draftPicks];
      const [item] = draftPicks.splice(index, 1);
      draftPicks.splice(nextIndex, 0, item);
      const plannedMoments = [...current.plannedMoments];
      const [plannedMoment] = plannedMoments.splice(index, 1);
      plannedMoments.splice(nextIndex, 0, plannedMoment);
      return { ...current, draftPicks, plannedMoments };
    });
  }

  async function resolveDraft() {
    const snapshot = get(state);
    if (snapshot.draftPicks.length === 0 || snapshot.resolving) return;
    const actor = snapshot.activeActor.defName;
    state.update((current) => ({ ...current, resolving: true, error: null }));
    try {
      const report = await resolveWeek({ actorDefName: actor, picks: snapshot.draftPicks });
      const summary = await gameSummary();
      const activeActor =
        summary.playableActors.find((candidate) => candidate.defName === actor) ??
        summary.playableActors[0] ??
        snapshot.activeActor;
      state.update((current) => ({
        ...current,
        summary,
        activeActor,
        draftPicks: [],
        plannedMoments: [],
        actionFeedback: null,
        lastOutcome: summarizeOutcome(report),
        savePath: defaultSavePath(summary),
        resolving: false
      }));
      navigateToRoute({ name: "story" });
    } catch (caught) {
      state.update((current) => ({
        ...current,
        resolving: false,
        error: errorMessage(caught)
      }));
    }
  }

  async function reloadGame() {
    state.update((current) => ({ ...current, shellLoading: true, error: null }));
    try {
      const summary = await loadGame();
      state.update((current) => ({
        ...current,
        summary,
        activeActor: summary.playableActors[0] ?? current.activeActor,
        draftPicks: [],
        plannedMoments: [],
        actionFeedback: null,
        lastOutcome: null,
        savePath: defaultSavePath(summary),
        shellLoading: false
      }));
      navigateToRoute({ name: "today" });
    } catch (caught) {
      state.update((current) => ({
        ...current,
        shellLoading: false,
        error: errorMessage(caught)
      }));
    }
  }

  async function saveCurrentGame() {
    const snapshot = get(state);
    state.update((current) => ({ ...current, saveMessage: null, error: null }));
    try {
      const save = await saveGame(snapshot.savePath);
      state.update((current) => ({
        ...current,
        loadPath: save.path ?? current.savePath,
        saveMessage: `Saved ${save.calendar.weekLabel}.`
      }));
    } catch (caught) {
      setError(errorMessage(caught));
    }
  }

  async function loadExistingSave() {
    const snapshot = get(state);
    state.update((current) => ({
      ...current,
      saveMessage: null,
      error: null,
      shellLoading: true
    }));
    try {
      const summary = await loadSave(snapshot.loadPath);
      state.update((current) => ({
        ...current,
        summary,
        activeActor: summary.playableActors[0] ?? current.activeActor,
        draftPicks: [],
        plannedMoments: [],
        actionFeedback: null,
        lastOutcome: null,
        savePath: defaultSavePath(summary),
        saveMessage: `Loaded ${summary.calendar.weekLabel}.`,
        shellLoading: false
      }));
      navigateToRoute({ name: "today" });
    } catch (caught) {
      state.update((current) => ({
        ...current,
        shellLoading: false,
        error: errorMessage(caught)
      }));
    }
  }

  return {
    state,
    actorDefName,
    setError,
    clearMessage,
    dismissFirstLoop,
    setDebugMode,
    setSavePath,
    setLoadPath,
    addAction,
    removePick,
    movePick,
    resolveDraft,
    reloadGame,
    saveCurrentGame,
    loadExistingSave
  };
}

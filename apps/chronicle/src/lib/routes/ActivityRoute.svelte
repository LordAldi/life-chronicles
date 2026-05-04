<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    activityBoardView,
    type ActivityBoardView,
    type DraftPlanPick,
    type GoalHookView,
    type UiActionCardView
  } from "../api";
  import PageLoaderCard from "../components/PageLoaderCard.svelte";
  import ActivityBoardPage from "../pages/ActivityBoardPage.svelte";

  export let actorDefName = "";
  export let draftPicks: DraftPlanPick[] = [];
  export let loadingBeats: readonly string[] = [];
  export let momentSlots: (total: number) => number[] = () => [];
  export let label: (value: string) => string = (value) => value;
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let actionCode: (action: UiActionCardView) => string = () => "AC";
  export let actionTone: (action: UiActionCardView) => string = () => "life";
  export let actionLinkedToGoal: (goals: GoalHookView[], action: UiActionCardView) => boolean =
    () => false;
  export let onLoadingChange: (loading: boolean) => void = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onAddAction: (action: UiActionCardView) => void | Promise<void> = () => {};

  let activityBoard: ActivityBoardView | null = null;
  let loading = false;
  let error: string | null = null;
  let loadedKey = "";
  let loadSequence = 0;

  function picksKey(picks: DraftPlanPick[]): string {
    return picks.map((pick) => `${pick.actionId}:${pick.targetDefName}`).join("|");
  }

  function errorMessage(value: unknown): string {
    const apiError = value as { code?: string; message?: string };
    return apiError?.message
      ? `${apiError.code ?? "error"}: ${apiError.message}`
      : value instanceof Error
        ? value.message
        : String(value);
  }

  async function loadActivity(actor: string) {
    const sequence = ++loadSequence;
    loading = true;
    error = null;
    onLoadingChange(true);
    try {
      const view = await activityBoardView({ actorDefName: actor, picks: draftPicks });
      if (sequence === loadSequence) activityBoard = view;
    } catch (caught) {
      if (sequence === loadSequence) error = errorMessage(caught);
    } finally {
      if (sequence === loadSequence) {
        loading = false;
        onLoadingChange(false);
      }
    }
  }

  $: activityKey = `${actorDefName}:${picksKey(draftPicks)}`;
  $: if (actorDefName && activityKey !== loadedKey) {
    loadedKey = activityKey;
    void loadActivity(actorDefName);
  }

  onDestroy(() => onLoadingChange(false));
</script>

{#if loading}
  <PageLoaderCard
    copy={{
      eyebrow: "Activity Board",
      title: "Finding playable moments",
      detail: "Checking goals, costs, locks, and available actions."
    }}
    beats={loadingBeats}
    className="panel-loader"
  />
{:else if error}
  <div class="message error">{error}</div>
{:else if activityBoard}
  <ActivityBoardPage
    {activityBoard}
    {momentSlots}
    {label}
    {goalTone}
    {actionCode}
    {actionTone}
    {actionLinkedToGoal}
    {onOpenEntity}
    {onAddAction}
  />
{/if}

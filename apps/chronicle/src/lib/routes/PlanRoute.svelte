<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    weekPlanView,
    type DraftPlanPick,
    type WeekPlanView
  } from "../api";
  import PageLoaderCard from "../components/PageLoaderCard.svelte";
  import { momentSlots } from "../gameUi";
  import PlanPage from "../pages/PlanPage.svelte";

  export let actorDefName = "";
  export let draftPicks: DraftPlanPick[] = [];
  export let resolving = false;
  export let loadingBeats: readonly string[] = [];
  export let onLoadingChange: (loading: boolean) => void = () => {};
  export let onOpenActivity: () => void | Promise<void> = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onMovePick: (index: number, delta: -1 | 1) => void | Promise<void> = () => {};
  export let onRemovePick: (index: number) => void | Promise<void> = () => {};
  export let onResolveDraft: () => void | Promise<void> = () => {};

  let weekPlan: WeekPlanView | null = null;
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

  async function loadPlan(actor: string) {
    const sequence = ++loadSequence;
    loading = true;
    error = null;
    onLoadingChange(true);
    try {
      const view = await weekPlanView({ actorDefName: actor, picks: draftPicks });
      if (sequence === loadSequence) weekPlan = view;
    } catch (caught) {
      if (sequence === loadSequence) error = errorMessage(caught);
    } finally {
      if (sequence === loadSequence) {
        loading = false;
        onLoadingChange(false);
      }
    }
  }

  $: planKey = `${actorDefName}:${picksKey(draftPicks)}`;
  $: if (actorDefName && planKey !== loadedKey) {
    loadedKey = planKey;
    void loadPlan(actorDefName);
  }

  onDestroy(() => onLoadingChange(false));
</script>

{#if loading}
  <PageLoaderCard
    copy={{
      eyebrow: "Plan",
      title: "Reading the week script",
      detail: "Checking slots, expected consequences, travel, and resolve readiness."
    }}
    beats={loadingBeats}
    className="panel-loader"
  />
{:else if error}
  <div class="message error">{error}</div>
{:else}
  <PlanPage
    {weekPlan}
    {resolving}
    {momentSlots}
    {onOpenActivity}
    {onOpenEntity}
    {onMovePick}
    {onRemovePick}
    {onResolveDraft}
  />
{/if}

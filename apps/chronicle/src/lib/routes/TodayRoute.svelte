<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    todayView,
    type GoalHookView,
    type TodayView,
    type UiActionCardView,
    type UiEntityLinkView
  } from "../api";
  import PageLoaderCard from "../components/PageLoaderCard.svelte";
  import TodayPage from "../pages/TodayPage.svelte";

  export let actorDefName = "";
  export let showFirstLoop = false;
  export let firstLoop: Array<{ code: string; title: string; detail: string }> = [];
  export let loadingBeats: readonly string[] = [];
  export let label: (value: string) => string = (value) => value;
  export let entityCode: (entity: UiEntityLinkView) => string = () => "EN";
  export let actionCode: (action: UiActionCardView) => string = () => "AC";
  export let actionTone: (action: UiActionCardView) => string = () => "life";
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let resourcePercent: (value: string) => number = () => 50;
  export let meterStyle: (percent: number) => string = () => "";
  export let onLoadingChange: (loading: boolean) => void = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onAddAction: (action: UiActionCardView) => void | Promise<void> = () => {};
  export let onOpenActivity: () => void | Promise<void> = () => {};
  export let onDismissFirstLoop: () => void = () => {};

  let today: TodayView | null = null;
  let loading = false;
  let error: string | null = null;
  let loadedActor = "";
  let loadSequence = 0;

  function errorMessage(value: unknown): string {
    const apiError = value as { code?: string; message?: string };
    return apiError?.message
      ? `${apiError.code ?? "error"}: ${apiError.message}`
      : value instanceof Error
        ? value.message
        : String(value);
  }

  async function loadToday(actor: string) {
    const sequence = ++loadSequence;
    loading = true;
    error = null;
    onLoadingChange(true);
    try {
      const view = await todayView({ actorDefName: actor });
      if (sequence === loadSequence) today = view;
    } catch (caught) {
      if (sequence === loadSequence) error = errorMessage(caught);
    } finally {
      if (sequence === loadSequence) {
        loading = false;
        onLoadingChange(false);
      }
    }
  }

  $: if (actorDefName && actorDefName !== loadedActor) {
    loadedActor = actorDefName;
    void loadToday(actorDefName);
  }

  onDestroy(() => onLoadingChange(false));
</script>

{#if loading}
  <PageLoaderCard
    copy={{
      eyebrow: "Today",
      title: "Opening the current scene",
      detail: "Reading the scene, resources, leads, and immediate moves."
    }}
    beats={loadingBeats}
    className="panel-loader"
  />
{:else if error}
  <div class="message error">{error}</div>
{:else if today}
  <TodayPage
    {today}
    {showFirstLoop}
    {firstLoop}
    {label}
    {entityCode}
    {actionCode}
    {actionTone}
    {goalTone}
    {resourcePercent}
    {meterStyle}
    {onOpenEntity}
    {onAddAction}
    {onOpenActivity}
    {onDismissFirstLoop}
  />
{/if}

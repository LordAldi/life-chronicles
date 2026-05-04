<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    entityPageView,
    entityPanel,
    type EntityPageView,
    type EntityPanelView,
    type GoalHookView,
    type UiActionCardView,
    type UiEntityLinkView
  } from "../api";
  import PageLoaderCard from "../components/PageLoaderCard.svelte";
  import EntityDossierPage from "../pages/EntityDossierPage.svelte";

  export let actorDefName = "";
  export let entityDefName = "";
  export let debugMode = false;
  export let sourceContext: string | null = null;
  export let loadingBeats: readonly string[] = [];
  export let label: (value: string) => string = (value) => value;
  export let entityCode: (entity: UiEntityLinkView) => string = () => "EN";
  export let actionCode: (action: UiActionCardView) => string = () => "AC";
  export let actionTone: (action: UiActionCardView) => string = () => "life";
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let statPercent: (value: number | null | undefined) => number = () => 50;
  export let meterStyle: (percent: number) => string = () => "";
  export let onLoadingChange: (loading: boolean) => void = () => {};
  export let onTitleChange: (title: string | null) => void = () => {};
  export let onBack: () => void | Promise<void> = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onAddAction: (action: UiActionCardView) => void | Promise<void> = () => {};
  export let onOpenPlan: () => void | Promise<void> = () => {};

  let entityPage: EntityPageView | null = null;
  let debugPanel: EntityPanelView | null = null;
  let debugPanelOpen = false;
  let debugLoading = false;
  let loading = false;
  let error: string | null = null;
  let loadedKey = "";
  let loadSequence = 0;

  function errorMessage(value: unknown): string {
    const apiError = value as { code?: string; message?: string };
    return apiError?.message
      ? `${apiError.code ?? "error"}: ${apiError.message}`
      : value instanceof Error
        ? value.message
        : String(value);
  }

  async function loadEntity(actor: string, entity: string) {
    const sequence = ++loadSequence;
    loading = true;
    error = null;
    debugPanel = null;
    debugPanelOpen = false;
    onTitleChange(null);
    onLoadingChange(true);
    try {
      const view = await entityPageView({ actorDefName: actor, entityDefName: entity });
      if (sequence === loadSequence) {
        entityPage = view;
        onTitleChange(view.header.title);
      }
    } catch (caught) {
      if (sequence === loadSequence) error = errorMessage(caught);
    } finally {
      if (sequence === loadSequence) {
        loading = false;
        onLoadingChange(false);
      }
    }
  }

  async function toggleDebugPanel() {
    if (!actorDefName || !entityDefName) return;
    debugPanelOpen = !debugPanelOpen;
    if (!debugPanelOpen || debugPanel) return;
    debugLoading = true;
    try {
      debugPanel = await entityPanel({
        entityDefName,
        actorContext: actorDefName,
        knownOnly: true
      });
    } catch (caught) {
      error = errorMessage(caught);
    } finally {
      debugLoading = false;
    }
  }

  $: entityKey = `${actorDefName}:${entityDefName}`;
  $: if (actorDefName && entityDefName && entityKey !== loadedKey) {
    loadedKey = entityKey;
    void loadEntity(actorDefName, entityDefName);
  }

  onDestroy(() => {
    onTitleChange(null);
    onLoadingChange(false);
  });
</script>

{#if loading}
  <PageLoaderCard
    copy={{
      eyebrow: "Dossier",
      title: "Opening entity page",
      detail: "Loading the typed player-facing dossier for this person, place, rumor, or subject."
    }}
    beats={loadingBeats}
    className="panel-loader"
  />
{:else if error}
  <div class="message error">{error}</div>
{:else if entityPage}
  <EntityDossierPage
    {entityPage}
    {debugMode}
    {debugPanelOpen}
    {debugLoading}
    {debugPanel}
    {sourceContext}
    {label}
    {entityCode}
    {actionCode}
    {actionTone}
    {goalTone}
    {statPercent}
    {meterStyle}
    {onBack}
    {onOpenEntity}
    {onAddAction}
    {onOpenPlan}
    onToggleDebugPanel={toggleDebugPanel}
  />
{/if}

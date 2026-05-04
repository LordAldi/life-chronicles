<script lang="ts">
  import EntityDetailSheet from "./EntityDetailSheet.svelte";
  import type { ActionMenuEntryInspectionView, EntityPanelView } from "../api";

  interface EntityRouteView {
    defName: string;
    displayName: string;
    section: string;
  }

  export let route: EntityRouteView | null = null;
  export let panel: EntityPanelView | null = null;
  export let loading = false;
  export let error: string | null = null;
  export let plannedCounts: Record<string, number> = {};
  export let canGoBack = false;
  export let canGoForward = false;
  export let onBack: () => void = () => {};
  export let onForward: () => void = () => {};
  export let onClose: () => void = () => {};
  export let onOpenEntity: (defName: string) => void = () => {};
  export let onPlanAction: (entry: ActionMenuEntryInspectionView, targetDefName: string) => void =
    () => {};

  $: title = panel?.entity.displayName ?? route?.displayName ?? "Entity";
  $: address = panel?.entity.defName ?? route?.defName ?? "";
  $: sectionLabel = route?.section ?? "Chronicle";
  $: perspective = panel?.perspective?.displayName ?? "the active actor";
</script>

<div class="chronicle-page entity-page">
  <nav class="entity-page-toolbar" aria-label="Entity page navigation">
    <div class="history-controls">
      <button type="button" onclick={onBack} disabled={!canGoBack}>Back</button>
      <button type="button" onclick={onForward} disabled={!canGoForward}>Forward</button>
    </div>
    <button class="text-button" type="button" onclick={onClose}>Back to {sectionLabel}</button>
  </nav>

  <header class="entity-page-heading">
    <div>
      <p class="page-kicker">{sectionLabel} Page</p>
      <h2 class="page-title">{title}</h2>
      <p class="page-note">
        What {perspective} can safely know here, with related names, places, story records,
        and local actions in reach.
      </p>
    </div>
    {#if address}
      <span class="entity-address">{address}</span>
    {/if}
  </header>

  <EntityDetailSheet
    {panel}
    {loading}
    {error}
    {plannedCounts}
    showHeading={false}
    onOpenEntity={onOpenEntity}
    onPlanAction={onPlanAction}
  />
</div>

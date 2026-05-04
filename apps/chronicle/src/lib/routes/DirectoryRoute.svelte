<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    mapDirectoryView,
    peopleDirectoryView,
    type PlayerDirectoryView
  } from "../api";
  import PageLoaderCard from "../components/PageLoaderCard.svelte";
  import {
    directoryPageSize,
    label,
    revealedSummary
  } from "../gameUi";
  import DirectoryPage from "../pages/DirectoryPage.svelte";

  export let actorDefName = "";
  export let mode: "people" | "map" = "people";
  export let query = "";
  export let filter = "spotlight";
  export let loadingBeats: readonly string[] = [];
  export let onLoadingChange: (loading: boolean) => void = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onDirectoryStateChange: (query: string, filter: string) => void = () => {};

  let directory: PlayerDirectoryView | null = null;
  let search = "";
  let activeFilter = "spotlight";
  let loading = false;
  let error: string | null = null;
  let loadedKey = "";
  let loadSequence = 0;
  let previousMode = mode;
  let previousRouteState = "";
  let applyingRouteState = false;

  function errorMessage(value: unknown): string {
    const apiError = value as { code?: string; message?: string };
    return apiError?.message
      ? `${apiError.code ?? "error"}: ${apiError.message}`
      : value instanceof Error
        ? value.message
        : String(value);
  }

  async function loadDirectory(reset = true) {
    if (!actorDefName) return;
    const sequence = ++loadSequence;
    loading = true;
    error = null;
    onLoadingChange(true);
    try {
      const request = {
        actorDefName,
        query: search,
        filter: activeFilter,
        cursor: reset ? null : directory?.nextCursor ?? null,
        limit: directoryPageSize
      };
      const view =
        mode === "people" ? await peopleDirectoryView(request) : await mapDirectoryView(request);
      if (sequence !== loadSequence) return;
      if (reset && view.filter !== activeFilter) {
        activeFilter = view.filter;
        loadedKey = `${mode}:${actorDefName}:${search.trim().toLowerCase()}:${activeFilter}`;
      }
      directory =
        reset || !directory
          ? view
          : {
              ...view,
              entries: [...directory.entries, ...view.entries],
              spotlight: directory.spotlight.length > 0 ? directory.spotlight : view.spotlight
            };
    } catch (caught) {
      if (sequence === loadSequence) error = errorMessage(caught);
    } finally {
      if (sequence === loadSequence) {
        loading = false;
        onLoadingChange(false);
      }
    }
  }

  $: if (mode !== previousMode) {
    previousMode = mode;
    directory = null;
    loadedKey = "";
    previousRouteState = "";
  }
  $: routeState = `${query}:${filter || "spotlight"}`;
  $: if (routeState !== previousRouteState) {
    previousRouteState = routeState;
    applyingRouteState = true;
    search = query;
    activeFilter = filter || "spotlight";
    directory = null;
    loadedKey = "";
    setTimeout(() => {
      applyingRouteState = false;
    });
  }
  $: localState = `${search}:${activeFilter}`;
  $: if (!applyingRouteState && localState !== previousRouteState) {
    onDirectoryStateChange(search, activeFilter);
  }
  $: directoryKey = `${mode}:${actorDefName}:${search.trim().toLowerCase()}:${activeFilter}`;
  $: if (actorDefName && directoryKey !== loadedKey) {
    loadedKey = directoryKey;
    void loadDirectory(true);
  }

  onDestroy(() => onLoadingChange(false));
</script>

{#if loading && !directory}
  <PageLoaderCard
    copy={{
      eyebrow: mode === "people" ? "People" : "Map",
      title: mode === "people" ? "Scouting the cast" : "Charting known places",
      detail: "Asking the backend for the next focused, player-facing page."
    }}
    beats={loadingBeats}
    className="panel-loader"
  />
{:else if error}
  <div class="message error">{error}</div>
{:else}
  <DirectoryPage
    {mode}
    entries={directory?.entries ?? []}
    totalCount={directory?.totalCount ?? 0}
    hasMore={directory?.hasMore ?? false}
    hiddenCount={Math.max(0, (directory?.totalCount ?? 0) - (directory?.entries.length ?? 0))}
    filters={directory?.facets ?? []}
    {label}
    {revealedSummary}
    bind:search
    bind:activeFilter
    onOpenEntity={onOpenEntity}
    onRevealMore={() => loadDirectory(false)}
  />
{/if}

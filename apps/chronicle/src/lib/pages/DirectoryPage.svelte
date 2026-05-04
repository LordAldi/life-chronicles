<script lang="ts">
  import type { PlayerDirectoryView } from "../api";

  type DirectoryEntry = PlayerDirectoryView["entries"][number];
  type DirectoryFilter = PlayerDirectoryView["facets"][number];

  export let mode: "people" | "map" = "people";
  export let entries: DirectoryEntry[] = [];
  export let totalCount = 0;
  export let hasMore = false;
  export let hiddenCount = 0;
  export let search = "";
  export let activeFilter = "spotlight";
  export let filters: DirectoryFilter[] = [];
  export let onOpenEntity: (defName: string) => void = () => {};
  export let onRevealMore: () => void | Promise<void> = () => {};
  export let label: (value: string) => string = (value) => value;
  export let revealedSummary: (visible: number, total: number) => string = (visible, total) =>
    `${visible} / ${total}`;

  $: isMap = mode === "map";
</script>

<section class="directory-game-page">
  <div class:map={isMap} class="directory-command-panel">
    <div>
      <p class="page-kicker">{isMap ? "Field Map" : "Scouting Board"}</p>
      <h2>{isMap ? "Known Places" : "Known Cast"}</h2>
      <p>{revealedSummary(entries.length, totalCount)} {isMap ? "places" : "leads"} visible</p>
    </div>
    <label class="directory-search">
      <span>Search</span>
      <input
        class="search-input"
        type="search"
        aria-label={isMap ? "Search Map" : "Search People"}
        placeholder={isMap ? "Place, district, vibe" : "Name, role, place"}
        bind:value={search}
      />
    </label>
  </div>

  <div class:map={isMap} class="directory-filter-row" aria-label={isMap ? "Map filters" : "People filters"}>
    {#each filters as filter}
      <button
        class:active={activeFilter === filter.id}
        type="button"
        onclick={() => (activeFilter = filter.id)}
      >
        <strong>{filter.label}</strong>
        <span>{filter.count} known</span>
      </button>
    {/each}
  </div>

  {#if entries.length === 0}
    <article class="empty-directory-panel">
      <p class="page-kicker">No Match</p>
      <h3>{isMap ? "No place comes to mind." : "No one stands out."}</h3>
      <p>{isMap ? "Try another location name or map filter." : "Try another name, place, or cast filter."}</p>
    </article>
  {:else}
    <div class="entity-card-grid directory-grid">
      {#each entries as entry}
        <button
          class:place={isMap}
          class="entity-card-button"
          type="button"
          onclick={() => onOpenEntity(entry.entity.defName)}
        >
          <strong>{entry.entity.displayName}</strong>
          <span>{isMap ? "Place" : label(entry.entity.kind)}</span>
          {#if entry.parentLocation}
            <em>{entry.parentLocation.displayName}</em>
          {:else if entry.tags.length > 0}
            <em>{entry.tags.slice(0, 2).map(label).join(" / ")}</em>
          {/if}
        </button>
      {/each}
    </div>
  {/if}

  {#if hasMore}
    <button class:map={isMap} class="load-more-button" type="button" onclick={onRevealMore}>
      {isMap ? "Reveal more places" : "Reveal more cast leads"}
      <span>{hiddenCount} hidden</span>
    </button>
  {/if}
</section>

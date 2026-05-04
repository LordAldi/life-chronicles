<script lang="ts">
  import type { EntityDirectoryEntryView } from "../api";

  export let title = "Directory";
  export let entries: EntityDirectoryEntryView[] = [];
  export let selectedDefName: string | null = null;
  export let search = "";
  export let filter = "all";
  export let filterOptions: Array<{ value: string; label: string }> = [];
  export let emptyText = "Nothing is visible here yet.";
  export let plannedCountsByTarget: Record<string, number> = {};
  export let onSearch: (value: string) => void = () => {};
  export let onFilter: (value: string) => void = () => {};
  export let onSelect: (defName: string) => void = () => {};

  let localSearch = search;
  let localFilter = filter;
  let lastSearchProp = search;
  let lastFilterProp = filter;

  function normalize(value: string) {
    return value.trim().toLowerCase();
  }

  function matchesFilter(entry: EntityDirectoryEntryView, selectedFilter: string) {
    const tags = entry.tags ?? [];
    return (
      selectedFilter === "all" ||
      entry.entity.kind === selectedFilter ||
      tags.includes(selectedFilter)
    );
  }

  function matchesSearch(entry: EntityDirectoryEntryView, query: string) {
    if (!query) {
      return true;
    }
    const tags = entry.tags ?? [];
    return (
      normalize(entry.entity.displayName).includes(query) ||
      normalize(entry.entity.defName).includes(query) ||
      normalize(entry.entity.kind).includes(query) ||
      normalize(entry.parentLocation?.displayName ?? "").includes(query) ||
      tags.some((tag) => normalize(tag).includes(query))
    );
  }

  function handleSearch(event: Event) {
    localSearch = (event.currentTarget as HTMLInputElement).value;
    onSearch(localSearch);
  }

  function setFilter(value: string) {
    localFilter = value;
    onFilter(value);
  }

  $: if (search !== lastSearchProp) {
    localSearch = search;
    lastSearchProp = search;
  }
  $: if (filter !== lastFilterProp) {
    localFilter = filter;
    lastFilterProp = filter;
  }
  $: normalizedSearch = normalize(localSearch);
  $: visibleEntries = (entries ?? []).filter(
    (entry) => matchesFilter(entry, localFilter) && matchesSearch(entry, normalizedSearch)
  );
</script>

<section class="directory-panel">
  <div class="panel-header">
    <h2>{title}</h2>
    <span>{visibleEntries.length} visible</span>
  </div>

  <input
    class="search-input"
    type="search"
    aria-label={`Search ${title}`}
    placeholder="Search"
    bind:value={localSearch}
    oninput={handleSearch}
  />

  {#if filterOptions.length > 0}
    <div class="filter-row" aria-label={`${title} filters`}>
      {#each filterOptions as option}
        <button
          class:active={localFilter === option.value}
          class="filter-button"
          type="button"
          onclick={() => setFilter(option.value)}
        >
          {option.label}
        </button>
      {/each}
    </div>
  {/if}

  {#if visibleEntries.length === 0}
    <p class="empty-note">{emptyText}</p>
  {:else}
    <ul class="directory-list">
      {#each visibleEntries as entry}
        <li>
          <button
            class:active={entry.entity.defName === selectedDefName}
            aria-pressed={entry.entity.defName === selectedDefName}
            class="directory-item"
            type="button"
            onclick={() => onSelect(entry.entity.defName)}
          >
            <span>
              <strong>{entry.entity.displayName}</strong>
              <small>{entry.entity.kind}</small>
            </span>
            {#if entry.parentLocation}
              <em>{entry.parentLocation.displayName}</em>
            {/if}
            {#if plannedCountsByTarget[entry.entity.defName] > 0}
              <mark>{plannedCountsByTarget[entry.entity.defName]} planned</mark>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

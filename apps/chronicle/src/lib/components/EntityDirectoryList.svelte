<script lang="ts">
  import type { EntityDirectoryEntryView } from "../api";

  export let title = "Directory";
  export let entries: EntityDirectoryEntryView[] = [];
  export let selectedDefName: string | null = null;
  export let search = "";
  export let filter = "all";
  export let filterOptions: Array<{ value: string; label: string }> = [];
  export let emptyText = "Nothing is visible here yet.";
  export let onSearch: (value: string) => void = () => {};
  export let onFilter: (value: string) => void = () => {};
  export let onSelect: (defName: string) => void = () => {};

  function normalize(value: string) {
    return value.trim().toLowerCase();
  }

  function matchesFilter(entry: EntityDirectoryEntryView) {
    return filter === "all" || entry.entity.kind === filter || entry.tags.includes(filter);
  }

  function matchesSearch(entry: EntityDirectoryEntryView) {
    const query = normalize(search);
    if (!query) {
      return true;
    }
    return (
      normalize(entry.entity.displayName).includes(query) ||
      normalize(entry.entity.defName).includes(query) ||
      entry.tags.some((tag) => normalize(tag).includes(query))
    );
  }

  function handleSearch(event: Event) {
    onSearch((event.currentTarget as HTMLInputElement).value);
  }

  $: visibleEntries = entries.filter((entry) => matchesFilter(entry) && matchesSearch(entry));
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
    value={search}
    oninput={handleSearch}
  />

  {#if filterOptions.length > 0}
    <div class="filter-row" aria-label={`${title} filters`}>
      {#each filterOptions as option}
        <button
          class:active={filter === option.value}
          class="filter-button"
          type="button"
          onclick={() => onFilter(option.value)}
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
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

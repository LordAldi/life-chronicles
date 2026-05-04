<script lang="ts">
  import type { ActionMenuEntryInspectionView, ActionMenuInspectionView, JsonValue } from "../api";

  export let actionMenu: ActionMenuInspectionView | null | undefined = null;
  export let plannedCounts: Record<string, number> = {};
  export let onAdd: ((entry: ActionMenuEntryInspectionView) => void) | null = null;
  export let hideLockedByDefault = true;

  let showUnavailable = !hideLockedByDefault;

  function weeklyCost(cost: JsonValue): string {
    if (cost && typeof cost === "object" && !Array.isArray(cost) && "weeklyActions" in cost) {
      const value = cost.weeklyActions;
      return typeof value === "number" ? `${value} action` : String(value);
    }
    return "cost varies";
  }

  function firstLock(entry: ActionMenuEntryInspectionView): string {
    return entry.lockedReasons[0]?.message ?? "Unavailable right now.";
  }

  function plannedCount(entry: ActionMenuEntryInspectionView): number {
    if (!actionMenu) {
      return 0;
    }
    return plannedCounts[`${entry.actionId}:${actionMenu.target.defName}`] ?? 0;
  }

  $: available = actionMenu?.entries.filter((entry) => entry.isAvailable) ?? [];
  $: locked = actionMenu?.entries.filter((entry) => !entry.isAvailable) ?? [];
</script>

<section class="action-preview">
  <div class="panel-header">
    <h2>Actions</h2>
    {#if actionMenu}
      <span>{actionMenu.availableCount} available</span>
    {/if}
  </div>

  {#if !actionMenu}
    <p class="empty-note">Select an entry to preview actions.</p>
  {:else}
    {#if locked.length > 0}
      <button
        class="subtle-toggle"
        type="button"
        aria-pressed={showUnavailable}
        onclick={() => (showUnavailable = !showUnavailable)}
      >
        {showUnavailable ? "Hide unavailable" : `Show unavailable (${locked.length})`}
      </button>
    {/if}

    <div class:single-column={!showUnavailable} class="action-columns">
      <div>
        <h3>Available</h3>
        {#if available.length === 0}
          <p class="empty-note">No available actions from this page.</p>
        {:else}
          <div class="action-stack">
            {#each available as entry}
              <article class:planned={plannedCount(entry) > 0} class="action-card available preview-action-card">
                <div>
                  <strong>{entry.displayName}</strong>
                  <span>{entry.category ?? "Action"} / {weeklyCost(entry.cost)}</span>
                  {#if plannedCount(entry) > 0}
                    <em>Planned {plannedCount(entry)}</em>
                  {/if}
                </div>
                {#if onAdd}
                  <button
                    class="add-action-button"
                    type="button"
                    aria-label={`Add ${entry.displayName} to the weekly plan`}
                    onclick={() => onAdd?.(entry)}
                  >
                    Add
                  </button>
                {/if}
              </article>
            {/each}
          </div>
        {/if}
      </div>

      {#if showUnavailable}
      <div>
        <h3>Locked</h3>
        {#if locked.length === 0}
          <p class="empty-note">Nothing locked for this target.</p>
        {:else}
          <div class="action-stack">
            {#each locked.slice(0, 8) as entry}
              <article class="action-card locked">
                <strong>{entry.displayName}</strong>
                <span>{firstLock(entry)}</span>
              </article>
            {/each}
          </div>
        {/if}
      </div>
      {/if}
    </div>
  {/if}
</section>

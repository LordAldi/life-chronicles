<script lang="ts">
  import type { ActionMenuEntryInspectionView, ActionMenuPanelView, JsonValue } from "../api";

  export let actionMenu: ActionMenuPanelView | null = null;
  export let selectedActionId: string | null = null;
  export let loading = false;
  export let error: string | null = null;
  export let onSelect: (actionId: string) => void = () => {};
  export let onAdd: (entry: ActionMenuEntryInspectionView) => void = () => {};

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

  $: available = actionMenu?.entries.filter((entry) => entry.isAvailable) ?? [];
  $: locked = actionMenu?.entries.filter((entry) => !entry.isAvailable) ?? [];
</script>

<section class="planner-actions">
  <div class="panel-header">
    <h2>Actions</h2>
    {#if actionMenu}
      <span>{actionMenu.availableCount} available</span>
    {/if}
  </div>

  {#if loading}
    <p class="empty-note">Checking the draft...</p>
  {:else if error}
    <p class="empty-note error-text">{error}</p>
  {:else if !actionMenu}
    <p class="empty-note">Choose a target to see draft-aware actions.</p>
  {:else}
    <div class="action-columns">
      <div>
        <h3>Available</h3>
        {#if available.length === 0}
          <p class="empty-note">No available actions from this target.</p>
        {:else}
          <div class="action-stack">
            {#each available as entry}
              <article
                class:active={selectedActionId === entry.actionId}
                class="action-card available selectable-action"
              >
                <button
                  class="action-select-button"
                  type="button"
                  aria-pressed={selectedActionId === entry.actionId}
                  onclick={() => onSelect(entry.actionId)}
                >
                  <strong>{entry.displayName}</strong>
                  <span>{entry.category ?? "Action"} | {weeklyCost(entry.cost)}</span>
                </button>
                <button
                  class="add-action-button"
                  type="button"
                  aria-label={`Add ${entry.displayName} to the weekly plan`}
                  onclick={() => onAdd(entry)}
                >
                  Add
                </button>
              </article>
            {/each}
          </div>
        {/if}
      </div>

      <div>
        <h3>Locked</h3>
        {#if locked.length === 0}
          <p class="empty-note">Nothing locked for this target.</p>
        {:else}
          <div class="action-stack">
            {#each locked.slice(0, 10) as entry}
              <article class="action-card locked">
                <strong>{entry.displayName}</strong>
                <span>{firstLock(entry)}</span>
              </article>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  {/if}
</section>

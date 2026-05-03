<script lang="ts">
  import type { ActionMenuEntryInspectionView, ActionMenuInspectionView, JsonValue } from "../api";

  export let actionMenu: ActionMenuInspectionView | null | undefined = null;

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
    <div class="action-columns">
      <div>
        <h3>Available</h3>
        {#if available.length === 0}
          <p class="empty-note">No available actions from this menu.</p>
        {:else}
          <div class="action-stack">
            {#each available as entry}
              <article class="action-card available">
                <strong>{entry.displayName}</strong>
                <span>{entry.category ?? "Action"} · {weeklyCost(entry.cost)}</span>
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
            {#each locked.slice(0, 8) as entry}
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

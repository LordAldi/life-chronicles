<script lang="ts">
  import type { DraftPlanPick, WeeklyPlanEntryReportView, WeeklyPlanReportView } from "../api";

  export let report: WeeklyPlanReportView | null = null;
  export let draftPicks: DraftPlanPick[] = [];
  export let onRemove: (index: number) => void = () => {};
  export let onMoveUp: (index: number) => void = () => {};
  export let onMoveDown: (index: number) => void = () => {};

  function entryFor(index: number): WeeklyPlanEntryReportView | undefined {
    return report?.entries.find((entry) => entry.slot === index + 1);
  }

  function pathText(entry: WeeklyPlanEntryReportView): string {
    const path = entry.travel?.path ?? [];
    if (path.length === 0) {
      return "";
    }
    return path.map((point) => point.displayName).join(" -> ");
  }
</script>

<section class="weekly-draft">
  <div class="budget-strip">
    <span>Budget <strong>{report?.budget ?? 0}</strong></span>
    <span>Used <strong>{report?.used ?? 0}</strong></span>
    <span>Remaining <strong>{report?.remaining ?? 0}</strong></span>
    <span class:invalid-budget={report && !report.isValid}>
      Status <strong>{report?.isValid ? "Valid" : "Needs work"}</strong>
    </span>
  </div>

  {#if report?.errors.length}
    <div class="planner-error-list" role="status" aria-live="polite">
      {#each report.errors as error}
        <p>{error.message}</p>
      {/each}
    </div>
  {/if}

  {#if draftPicks.length === 0}
    <article class="panel wide-panel">
      <h2>No picks yet</h2>
      <p class="muted">Choose a target and add an available action to start shaping the week.</p>
    </article>
  {:else}
    <ol class="plan-slot-list">
      {#each draftPicks as pick, index}
        {@const entry = entryFor(index)}
        <li class="plan-slot">
          <div class="plan-slot-main">
            <span class="slot-number">Slot {index + 1}</span>
            <strong>{entry?.displayName ?? pick.actionId}</strong>
            <small>{entry?.target.displayName ?? pick.targetDefName}</small>
            {#if entry}
              <span class="cost-line">
                Action {entry.actionWeeklyCost} | Travel {entry.travelWeeklyCost} | Total {entry.totalWeeklyCost}
              </span>
              {#if entry.travel}
                <em>{pathText(entry)}</em>
              {/if}
            {:else}
              <span class="cost-line">This pick is not currently valid.</span>
            {/if}
          </div>
          <div class="slot-controls">
            <button
              type="button"
              aria-label={`Move slot ${index + 1} up`}
              onclick={() => onMoveUp(index)}
              disabled={index === 0}
            >
              Up
            </button>
            <button
              type="button"
              aria-label={`Move slot ${index + 1} down`}
              onclick={() => onMoveDown(index)}
              disabled={index === draftPicks.length - 1}
            >
              Down
            </button>
            <button type="button" aria-label={`Remove slot ${index + 1}`} onclick={() => onRemove(index)}>
              Remove
            </button>
          </div>
        </li>
      {/each}
    </ol>
  {/if}
</section>

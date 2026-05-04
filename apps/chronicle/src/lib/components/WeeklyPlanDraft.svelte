<script lang="ts">
  import EntityLink from "./EntityLink.svelte";
  import type {
    ApiErrorView,
    DraftPlanPick,
    EntityReferenceView,
    WeeklyPlanEntryReportView,
    WeeklyPlanReportView
  } from "../api";

  export let report: WeeklyPlanReportView | null = null;
  export let draftPicks: DraftPlanPick[] = [];
  export let onRemove: (index: number) => void = () => {};
  export let onMoveUp: (index: number) => void = () => {};
  export let onMoveDown: (index: number) => void = () => {};
  export let onOpenEntity: (defName: string) => void = () => {};

  function entryFor(index: number): WeeklyPlanEntryReportView | undefined {
    return report?.entries.find((entry) => entry.slot === index + 1);
  }

  function pathPoints(entry: WeeklyPlanEntryReportView): EntityReferenceView[] {
    return entry.travel?.path ?? [];
  }

  function friendlyError(error: ApiErrorView): string {
    if (error.code === "unavailable_action_target") {
      if (error.message.includes("different kind of target") || error.message.includes("target query")) {
        return "One pick does not fit that target. Choose a different target or action.";
      }
      return error.message.replace(/Action ([^ ]+) is not available/, "That action is not available");
    }
    if (error.code === "budget_exceeded") {
      return error.message.replace("Plan uses", "This week uses");
    }
    if (error.code === "no_travel_path") {
      return "One target cannot be reached from the current route.";
    }
    if (error.code === "blocked_travel_policy") {
      return "One pick requires travel that this action does not allow.";
    }
    return error.message;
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
        <p>{friendlyError(error)}</p>
      {/each}
    </div>
  {/if}

  {#if draftPicks.length === 0}
    <article class="panel wide-panel">
      <h2>No picks yet</h2>
      <p class="muted">The week has not been shaped yet.</p>
    </article>
  {:else}
    <ol class="plan-slot-list">
      {#each draftPicks as pick, index}
        {@const entry = entryFor(index)}
        <li class="plan-slot">
          <div class="plan-slot-main">
            <span class="slot-number">Slot {index + 1}</span>
            <strong>{entry?.displayName ?? pick.actionId}</strong>
            {#if entry}
              <small><EntityLink entity={entry.target} variant="subtle" onOpen={onOpenEntity} /></small>
            {:else}
              <small>{pick.targetDefName}</small>
            {/if}
            {#if entry}
              <span class="cost-line">
                Action {entry.actionWeeklyCost} / Travel {entry.travelWeeklyCost} / Total {entry.totalWeeklyCost}
              </span>
              {#if pathPoints(entry).length > 0}
                <em class="travel-path">
                  {#each pathPoints(entry) as point, pointIndex}
                    {#if pointIndex > 0}
                      <span>to</span>
                    {/if}
                    <EntityLink entity={point} variant="subtle" onOpen={onOpenEntity} />
                  {/each}
                </em>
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

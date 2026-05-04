<script lang="ts">
  import type { WeekPlanView } from "../api";

  export let weekPlan: WeekPlanView | null = null;
  export let resolving = false;
  export let momentSlots: (total: number) => number[] = () => [];
  export let onOpenActivity: () => void | Promise<void> = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onMovePick: (index: number, delta: -1 | 1) => void | Promise<void> = () => {};
  export let onRemovePick: (index: number) => void | Promise<void> = () => {};
  export let onResolveDraft: () => void | Promise<void> = () => {};
</script>

<section class="plan-game-page">
  {#if weekPlan}
    <div class="budget-strip game-budget">
      <span class="budget-label">{weekPlan.calendar.weekLabel}</span>
      <span>{weekPlan.calendar.dateRangeLabel}</span>
      <div class="moment-track" aria-label={`${weekPlan.budget.used} of ${weekPlan.budget.total} moments spent`}>
        {#each momentSlots(weekPlan.budget.total) as moment}
          <i class:spent={moment < weekPlan.budget.used}></i>
        {/each}
      </div>
      <span>Left <strong>{weekPlan.budget.remaining}</strong></span>
      <span>Status <strong>{weekPlan.budget.isValid ? "Ready" : "Needs care"}</strong></span>
    </div>
    {#if weekPlan.errors.length > 0}
      <div class="message error">
        {#each weekPlan.errors as planError}
          <p>{planError.message}</p>
        {/each}
      </div>
    {/if}
    <div class="plan-slot-list">
      {#if weekPlan.slots.length === 0}
        <article class="scene-card compact">
          <h3>Your week is open.</h3>
          <p>Pick a few moments to shape what happens next.</p>
          <button type="button" onclick={onOpenActivity}>Open Activity Board</button>
        </article>
      {:else}
        {#each weekPlan.slots as slot, index}
          <article class:invalid={!slot.isValid} class="plan-slot game-plan-slot">
            <div class="timeline-pin">{slot.slot}</div>
            <div class="plan-slot-main">
              <span class="slot-number">Moment {slot.slot}</span>
              <strong>{slot.title}</strong>
              <small>{slot.target.displayName} / {slot.cost}</small>
              {#if slot.expectedConsequence}
                <p class="expected-consequence">{slot.expectedConsequence}</p>
              {/if}
              {#if slot.travel.length > 0}
                <div class="travel-line">
                  {#each slot.travel as stop}
                    <button class="entity-pill" type="button" onclick={() => onOpenEntity(stop.defName)}>{stop.displayName}</button>
                  {/each}
                </div>
              {/if}
            </div>
            <div class="slot-controls">
              <button type="button" disabled={index === 0} onclick={() => onMovePick(index, -1)}>Up</button>
              <button type="button" disabled={index === weekPlan!.slots.length - 1} onclick={() => onMovePick(index, 1)}>Down</button>
              <button type="button" onclick={() => onRemovePick(index)}>Remove</button>
            </div>
          </article>
        {/each}
      {/if}
    </div>
    <section class="resolve-panel">
      <button type="button" onclick={onOpenActivity}>Add Moment</button>
      <button type="button" disabled={!weekPlan.canResolve || resolving} onclick={onResolveDraft}>
        {resolving ? "Resolving..." : "Resolve Week"}
      </button>
    </section>
  {/if}
</section>

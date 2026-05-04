<script lang="ts">
  import type { ActivityBoardView, GoalHookView, UiActionCardView } from "../api";
  import { goalConsequenceText, goalDeadlineLabel } from "../gameUi";

  export let activityBoard: ActivityBoardView;
  export let momentSlots: (total: number) => number[] = () => [];
  export let label: (value: string) => string = (value) => value;
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let actionCode: (action: UiActionCardView) => string = () => "AC";
  export let actionTone: (action: UiActionCardView) => string = () => "life";
  export let actionLinkedToGoal: (goals: GoalHookView[], action: UiActionCardView) => boolean =
    () => false;
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onAddAction: (action: UiActionCardView) => void | Promise<void> = () => {};
</script>

<section class="activity-board">
  <div class="budget-strip game-budget">
    <span class="budget-label">{activityBoard.calendar.weekLabel}</span>
    <span>{activityBoard.calendar.dateRangeLabel}</span>
    <div class="moment-track" aria-label={`${activityBoard.budget.used} of ${activityBoard.budget.total} moments spent`}>
      {#each momentSlots(activityBoard.budget.total) as moment}
        <i class:spent={moment < activityBoard.budget.used}></i>
      {/each}
    </div>
    <span>Left <strong>{activityBoard.budget.remaining}</strong></span>
    <span>Status <strong>{activityBoard.budget.isValid ? "Ready" : "Needs care"}</strong></span>
  </div>

  {#if activityBoard.goals.length > 0}
    <section class="goal-strip activity-goals" aria-label="Goal-linked moves">
      {#each activityBoard.goals as goal}
        {@const deadline = goalDeadlineLabel(goal)}
        {@const consequence = goalConsequenceText(goal)}
        <article class={`goal-card goal-${goalTone(goal)}`}>
          <div>
            <div class="goal-meta-row">
              <span>{goal.presentation?.categoryLabel ?? label(goal.status)}</span>
              {#if deadline}
                <span class={`goal-deadline-chip deadline-${goal.deadline?.state ?? "open"}`}>{deadline}</span>
              {/if}
            </div>
            <strong>{goal.title}</strong>
            <p>{goal.summary}</p>
            {#if consequence}
              <p class="goal-consequence">{consequence}</p>
            {/if}
            {#if goal.actions[0]?.recommendationReason}
              <small class="recommendation-reason">{goal.actions[0].recommendationReason}</small>
            {/if}
          </div>
          {#if goal.links.length > 0}
            <button class="secondary-action" type="button" onclick={() => onOpenEntity(goal.links[0].defName)}>
              Open Lead
            </button>
          {/if}
        </article>
      {/each}
    </section>
  {/if}

  {#if activityBoard.suggested.length > 0}
    <section class="panel activity-category-panel suggested-panel">
      <div class="panel-header">
        <h3>Suggested openings</h3>
        <span>{activityBoard.suggested.length} options</span>
      </div>
      <div class="choice-grid">
        {#each activityBoard.suggested as action}
          <article class:goal-linked={actionLinkedToGoal(activityBoard.goals, action)} class={`choice-card action-${actionTone(action)}`}>
            <div class="action-rune">{actionCode(action)}</div>
            <div class="choice-content">
              <div class="choice-title-row">
                <strong>{action.title}</strong>
                <span>{action.cost}</span>
              </div>
              <button class="target-link" type="button" onclick={() => onOpenEntity(action.target.defName)}>
                {action.target.displayName}
              </button>
              {#if action.description}<p class="action-outcome">{action.description}</p>{/if}
            </div>
            <button type="button" onclick={() => onAddAction(action)}>Plan</button>
          </article>
        {/each}
      </div>
    </section>
  {/if}

  {#each activityBoard.categories as category}
    <section class="panel activity-category-panel">
      <div class="panel-header">
        <h3>{category.label}</h3>
        <span>{category.actions.length} moves</span>
      </div>
      <div class="choice-grid">
        {#each category.actions as action}
          <article class:goal-linked={actionLinkedToGoal(activityBoard.goals, action)} class:locked={!action.isAvailable} class:planned={action.plannedCount > 0} class={`choice-card action-${actionTone(action)}`}>
            <div class="action-rune">{actionCode(action)}</div>
            <div class="choice-content">
              <div class="choice-title-row">
                <strong>{action.title}</strong>
                <span>{action.cost}</span>
              </div>
              <button class="target-link" type="button" onclick={() => onOpenEntity(action.target.defName)}>
                {action.target.displayName}
              </button>
              {#if action.lockedReason}
                <em>{action.lockedReason}</em>
              {:else if action.outcome}
                <p class="action-outcome">{action.outcome}</p>
              {/if}
              {#if action.plannedCount > 0}
                <span class="planned-badge">Queued {action.plannedCount}</span>
              {/if}
            </div>
            <button type="button" disabled={!action.isAvailable} onclick={() => onAddAction(action)}>
              {action.plannedCount > 0 ? `Planned ${action.plannedCount}` : "Plan"}
            </button>
          </article>
        {/each}
      </div>
    </section>
  {/each}
</section>

<script lang="ts">
  import type { GoalHookView, TodayView, UiActionCardView, UiEntityLinkView } from "../api";
  import { goalConsequenceText, goalDeadlineLabel } from "../gameUi";

  export let today: TodayView;
  export let showFirstLoop = false;
  export let firstLoop: Array<{ code: string; title: string; detail: string }> = [];
  export let label: (value: string) => string = (value) => value;
  export let entityCode: (entity: UiEntityLinkView) => string = () => "EN";
  export let actionCode: (action: UiActionCardView) => string = () => "AC";
  export let actionTone: (action: UiActionCardView) => string = () => "life";
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let resourcePercent: (value: string) => number = () => 50;
  export let meterStyle: (percent: number) => string = () => "";
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onAddAction: (action: UiActionCardView) => void | Promise<void> = () => {};
  export let onOpenActivity: () => void | Promise<void> = () => {};
  export let onDismissFirstLoop: () => void = () => {};

  function primaryGoalAction(goal: GoalHookView): UiActionCardView | null {
    return goal.actions.find((action) => action.isAvailable) ?? goal.actions[0] ?? null;
  }
</script>

<section class="today-layout">
  {#if showFirstLoop}
    <article class="first-loop-card">
      <div>
        <p class="page-kicker">First Week</p>
        <h3>Make a choice, lock the week, read the fallout.</h3>
      </div>
      <div class="mini-flow">
        {#each firstLoop as step}
          <span><strong>{step.code}</strong>{step.title}</span>
        {/each}
      </div>
      <button class="secondary-action" type="button" onclick={onDismissFirstLoop}>
        Begin
      </button>
    </article>
  {/if}

  <section class="today-stage">
    <article class="scene-card scene-card-hero">
      <div class="scene-plate">
        <span>{today.location?.displayName ?? "Somewhere"} / {today.calendar.termLabel}</span>
        <strong>{today.calendar.date.label} / {today.calendar.weekLabel}</strong>
      </div>
      <div class="scene-copy">
        <p class="page-kicker">Current Scene</p>
        <h3>{today.scene.title}</h3>
        {#each today.scene.body as paragraph}
          <p>{paragraph}</p>
        {/each}
      </div>
      <aside class="scene-sidecar">
        <h3>Live Leads</h3>
        {#if today.scene.links.length > 0}
          <div class="lead-list">
            {#each today.scene.links as link}
              <button class="lead-link" type="button" onclick={() => onOpenEntity(link.defName)}>
                <span>{entityCode(link)}</span>
                <strong>{link.displayName}</strong>
              </button>
            {/each}
          </div>
        {:else}
          <p class="empty-note">No live leads yet.</p>
        {/if}
      </aside>
    </article>

    <div class="status-row game-status-row">
      {#each today.resources as resource}
        <div
          class:good={resource.tone === "good"}
          class:warning={resource.tone === "warning"}
          class:bad={resource.tone === "bad"}
          class:story={resource.tone === "story"}
          class="status-chip"
          style={meterStyle(resourcePercent(resource.value))}
        >
          <span class="chip-label">{resource.label}</span>
          <span class="chip-value">{resource.value}</span>
          <span class="resource-meter" aria-hidden="true"><i></i></span>
        </div>
      {/each}
    </div>

    {#if today.goals.length > 0}
      <section class="goal-strip" aria-label="Active story hooks">
        {#each today.goals as goal}
          {@const action = primaryGoalAction(goal)}
          {@const deadline = goalDeadlineLabel(goal)}
          {@const consequence = goalConsequenceText(goal)}
          <article class={`goal-card goal-${goalTone(goal)}`}>
            <div>
              <div class="goal-meta-row">
                <span>{goal.presentation?.categoryLabel ?? label(goal.kind)}</span>
                {#if deadline}
                  <span class={`goal-deadline-chip deadline-${goal.deadline?.state ?? "open"}`}>{deadline}</span>
                {/if}
              </div>
              <strong>{goal.title}</strong>
              <p>{goal.summary}</p>
              {#if consequence}
                <p class="goal-consequence">{consequence}</p>
              {/if}
              {#if action?.recommendationReason}
                <small class="recommendation-reason">{action.recommendationReason}</small>
              {/if}
              {#if action && !action.isAvailable && action.lockedReason}
                <small class="goal-lock-note">{action.lockedReason}</small>
              {/if}
            </div>
            {#if action}
              <button type="button" disabled={!action.isAvailable} onclick={() => onAddAction(action)}>
                {action.title}
              </button>
            {/if}
          </article>
        {/each}
      </section>
    {/if}
  </section>

  <section class="choice-section command-panel">
    <div class="panel-header command-header">
      <div>
        <p class="page-kicker">Next Move</p>
        <h3>Choose the next beat</h3>
      </div>
      <button class="secondary-action" type="button" onclick={onOpenActivity}>Open Activity Board</button>
    </div>
    <div class="choice-grid">
      {#each today.choices as action}
        <article class:locked={!action.isAvailable} class:planned={action.plannedCount > 0} class={`choice-card action-${actionTone(action)}`}>
          <div class="action-rune">{actionCode(action)}</div>
          <div class="choice-content">
            <div class="choice-title-row">
              <strong>{action.title}</strong>
              <span>{action.cost}</span>
            </div>
            <button class="target-link" type="button" onclick={() => onOpenEntity(action.target.defName)}>
              {action.target.displayName}
            </button>
            {#if action.outcome}
              <p class="action-outcome">{action.outcome}</p>
            {/if}
            {#if action.lockedReason}
              <em>{action.lockedReason}</em>
            {/if}
            {#if action.plannedCount > 0}
              <span class="planned-badge">Queued {action.plannedCount}</span>
            {/if}
          </div>
          <button type="button" disabled={!action.isAvailable} onclick={() => onAddAction(action)}>
            {action.plannedCount > 0 ? "Plan again" : "Plan"}
          </button>
        </article>
      {/each}
    </div>
  </section>

  {#if today.suggestions.length > 0}
    <aside class="lead-panel">
      <div class="panel-header">
        <h3>Other playable leads</h3>
        <span>{today.suggestions.length}</span>
      </div>
      <div class="quick-lead-grid">
        {#each today.suggestions as action}
          <button class={`quick-lead action-${actionTone(action)}`} type="button" disabled={!action.isAvailable} onclick={() => onAddAction(action)}>
            <span>{actionCode(action)}</span>
            <strong>{action.title}</strong>
            <small>{action.target.displayName} / {action.cost}</small>
          </button>
        {/each}
      </div>
    </aside>
  {/if}
</section>

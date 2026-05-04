<script lang="ts">
  import type { GoalHookView, StoryFeedView, UiEntityLinkView } from "../api";
  import { goalConsequenceText, goalDeadlineLabel } from "../gameUi";

  export let storyFeed: StoryFeedView | null = null;
  export let lastOutcome: {
    title: string;
    body: string[];
    changes: Array<{ label: string; value: string; tone: string }>;
    dateLabel?: string;
    weekLabel?: string;
  } | null = null;
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let label: (value: string) => string = (value) => value;
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};

  function openFirstLead(links: UiEntityLinkView[]) {
    const first = links[0];
    if (first) onOpenEntity(first.defName);
  }
</script>

<section class="story-game-page">
  {#if lastOutcome}
    <article class="scene-card outcome-card">
      <div class="timeline-pin">!</div>
      <div>
        <p class="page-kicker">Latest Outcome{lastOutcome.dateLabel ? ` / ${lastOutcome.dateLabel}` : ""}</p>
        <h3>{lastOutcome.title}</h3>
        {#each lastOutcome.body as paragraph}
          <p>{paragraph}</p>
        {/each}
      </div>
      <div class="change-chip-row">
        {#each lastOutcome.changes as change}
          <span class="change-chip">{change.label}: {change.value}</span>
        {/each}
      </div>
    </article>
  {/if}

  {#if storyFeed}
    <div class="story-date-strip">
      <span>{storyFeed.calendar.weekLabel}</span>
      <strong>{storyFeed.calendar.dateRangeLabel}</strong>
      <small>{storyFeed.calendar.termLabel}</small>
    </div>

    {#if storyFeed.goals.length > 0}
      <section class="goal-strip story-goals" aria-label="Story goals">
        {#each storyFeed.goals as goal}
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
              <button class="secondary-action" type="button" onclick={() => openFirstLead(goal.links)}>
                Open Lead
              </button>
            {/if}
          </article>
        {/each}
      </section>
    {/if}

    <div class="story-timeline">
      {#each storyFeed.items as item, index}
        <article class="story-card">
          <div class="timeline-pin">{index + 1}</div>
          <div class="story-card-body">
            <h3>{item.title}</h3>
            {#each item.body as paragraph}
              <p>{paragraph}</p>
            {/each}
            <div class="pill-row">
              {#each item.links as link}
                <button class="entity-pill" type="button" onclick={() => onOpenEntity(link.defName)}>
                  {link.displayName}
                </button>
              {/each}
            </div>
            {#if item.changes.length > 0}
              <div class="change-chip-row">
                {#each item.changes as change}
                  <span class="change-chip">{change.label}{change.after ? ` ${change.after}` : ""}</span>
                {/each}
              </div>
            {/if}
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>

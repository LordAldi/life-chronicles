<script lang="ts">
  import type {
    EventRecordView,
    JsonValue,
    ReactionRecordView,
    StateChangeView,
    WeekResolutionReportView
  } from "../api";

  export let resolution: WeekResolutionReportView | null = null;

  function label(value: string): string {
    return value
      .replace(/^core\.(event|reaction)\./, "")
      .replace(/([a-z])([A-Z])/g, "$1 $2")
      .replace(/[_.-]+/g, " ")
      .replace(/\b\w/g, (letter) => letter.toUpperCase());
  }

  function valueText(value: JsonValue): string {
    if (Array.isArray(value)) {
      return value.map(valueText).join(", ");
    }
    if (value && typeof value === "object") {
      return JSON.stringify(value);
    }
    if (value === null || value === undefined) {
      return "None";
    }
    return String(value);
  }

  function changeLine(change: StateChangeView): string {
    return `${label(change.entity_def_name)} ${label(change.component)}.${label(change.field)}: ${valueText(change.before)} -> ${valueText(change.after)}`;
  }

  function eventLine(event: EventRecordView): string {
    return `${label(event.event_type)}: ${label(event.source)} -> ${label(event.target)} at ${label(event.location)}`;
  }

  function reactionLine(reaction: ReactionRecordView): string {
    return `${label(reaction.reaction_id)}: ${label(reaction.observer_def_name)} noticed ${label(reaction.source_def_name)} and ${label(reaction.target_def_name)}`;
  }

  function hasPayload(value: JsonValue): boolean {
    return Boolean(value && typeof value === "object" && !Array.isArray(value));
  }
</script>

<section class="chronicle-recap">
  {#if !resolution}
    <div class="recap-placeholder">
      <strong>Chronicle Recap</strong>
      <p>Nothing has been resolved in this desktop session yet.</p>
    </div>
  {:else}
    <div class="recap-heading">
      <p class="page-kicker">Chronicle Recap</p>
      <h2>Week {resolution.finalClock.week}</h2>
      <p>
        {resolution.schedule.playerPlan.actor.displayName}'s week used
        {resolution.schedule.playerPlan.used} of {resolution.schedule.playerPlan.budget} actions.
        {resolution.schedule.npcPlans.length} NPC plans moved alongside it.
      </p>
    </div>

    <div class="recap-stats">
      <span>Rounds <strong>{resolution.schedule.roundCount}</strong></span>
      <span>Events <strong>{resolution.eventLog.events.length}</strong></span>
      <span>Reactions <strong>{resolution.reactions.length}</strong></span>
      <span>Changes <strong>{resolution.changes.length}</strong></span>
    </div>

    <div class="round-list">
      {#each resolution.rounds as round}
        <article class="round-card">
          <div class="round-heading">
            <h3>Round {round.round}</h3>
            <span>{round.actorResults.length} actions</span>
          </div>

          {#if round.renderedTextLog.renderedText.length > 0}
            <div class="recap-text-stack">
              {#each round.renderedTextLog.renderedText as text}
                <p>{text.text}</p>
              {/each}
            </div>
          {/if}

          <div class="recap-columns">
            <section>
              <h4>Events</h4>
              {#if round.eventLog.events.length === 0}
                <p class="empty-note">No major events.</p>
              {:else}
                <ul class="recap-list">
                  {#each round.eventLog.events.slice(0, 6) as event}
                    <li>
                      <span>{eventLine(event)}</span>
                      {#if hasPayload(event.payload)}
                        <details>
                          <summary>Payload</summary>
                          <pre>{valueText(event.payload)}</pre>
                        </details>
                      {/if}
                    </li>
                  {/each}
                </ul>
              {/if}
            </section>

            <section>
              <h4>Reactions</h4>
              {#if round.reactions.length === 0}
                <p class="empty-note">No visible ripples.</p>
              {:else}
                <ul class="recap-list">
                  {#each round.reactions.slice(0, 6) as reaction}
                    <li>{reactionLine(reaction)}</li>
                  {/each}
                </ul>
              {/if}
            </section>
          </div>

          {#if round.changes.length > 0}
            <section class="change-section">
              <h4>Notable Changes</h4>
              <ul class="recap-list change-list">
                {#each round.changes.slice(0, 8) as change}
                  <li>{changeLine(change)}</li>
                {/each}
              </ul>
            </section>
          {/if}
        </article>
      {/each}
    </div>
  {/if}
</section>

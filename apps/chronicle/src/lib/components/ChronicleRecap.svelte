<script lang="ts">
  import type {
    AggregateUpdateRecordView,
    EventRecordView,
    EntityReferenceView,
    JsonValue,
    ReactionRecordView,
    RumorSpreadRecordView,
    StateChangeView,
    WeekResolutionReportView
  } from "../api";

  export let resolution: WeekResolutionReportView | null = null;
  export let onOpenEntity: (defName: string) => void = () => {};
  export let entityLabel: (defName: string) => string = (defName) => label(defName);
  export let linkableEntities: EntityReferenceView[] = [];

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

  function hasPayload(value: JsonValue): boolean {
    return Boolean(value && typeof value === "object" && !Array.isArray(value));
  }

  function changeField(change: StateChangeView): string {
    return `${label(change.component)}.${label(change.field)}`;
  }

  function eventTitle(event: EventRecordView): string {
    return label(event.event_type);
  }

  function reactionTitle(reaction: ReactionRecordView): string {
    return label(reaction.reaction_id);
  }

  function rumorSpreadTitle(spread: RumorSpreadRecordView): string {
    return spread.message || label(spread.rule_id);
  }

  function aggregateTitle(update: AggregateUpdateRecordView): string {
    return update.message || label(update.rule_id);
  }

  function textSegments(text: string): Array<{ text: string; entity?: EntityReferenceView }> {
    const candidates = linkableEntities
      .filter((entity, index, all) => {
        return (
          entity.displayName.length >= 3 &&
          all.findIndex((candidate) => candidate.defName === entity.defName) === index
        );
      })
      .sort((left, right) => right.displayName.length - left.displayName.length);
    const segments: Array<{ text: string; entity?: EntityReferenceView }> = [];
    let position = 0;
    const lowerText = text.toLowerCase();

    while (position < text.length) {
      let match:
        | {
            entity: EntityReferenceView;
            index: number;
          }
        | null = null;
      for (const entity of candidates) {
        const index = lowerText.indexOf(entity.displayName.toLowerCase(), position);
        if (index >= 0 && (!match || index < match.index)) {
          match = { entity, index };
        }
      }

      if (!match) {
        segments.push({ text: text.slice(position) });
        break;
      }
      if (match.index > position) {
        segments.push({ text: text.slice(position, match.index) });
      }
      segments.push({
        text: text.slice(match.index, match.index + match.entity.displayName.length),
        entity: match.entity
      });
      position = match.index + match.entity.displayName.length;
    }

    return segments;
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
      <span>Events <strong>{resolution.eventCount}</strong></span>
      <span>Reactions <strong>{resolution.reactionCount}</strong></span>
      <span>Rumors <strong>{resolution.rumorSpreadCount}</strong></span>
      <span>Background <strong>{resolution.aggregateUpdateCount}</strong></span>
      <span>Changes <strong>{resolution.changeCount}</strong></span>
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
                <p>
                  {#each textSegments(text.text) as segment}
                    {#if segment.entity}
                      <button
                        class="entity-link inline"
                        type="button"
                        onclick={() => segment.entity && onOpenEntity(segment.entity.defName)}
                      >
                        {segment.text}
                      </button>
                    {:else}
                      {segment.text}
                    {/if}
                  {/each}
                </p>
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
                      <span class="recap-line">
                        <strong>{eventTitle(event)}</strong>
                        <button class="entity-link inline" type="button" onclick={() => onOpenEntity(event.source)}>
                          {entityLabel(event.source)}
                        </button>
                        <span>with</span>
                        <button class="entity-link inline" type="button" onclick={() => onOpenEntity(event.target)}>
                          {entityLabel(event.target)}
                        </button>
                        <span>at</span>
                        <button class="entity-link inline" type="button" onclick={() => onOpenEntity(event.location)}>
                          {entityLabel(event.location)}
                        </button>
                      </span>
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
                    <li>
                      <span class="recap-line">
                        <strong>{reactionTitle(reaction)}</strong>
                        <button
                          class="entity-link inline"
                          type="button"
                          onclick={() => onOpenEntity(reaction.observer_def_name)}
                        >
                          {entityLabel(reaction.observer_def_name)}
                        </button>
                        <span>noticed</span>
                        <button
                          class="entity-link inline"
                          type="button"
                          onclick={() => onOpenEntity(reaction.source_def_name)}
                        >
                          {entityLabel(reaction.source_def_name)}
                        </button>
                        <span>and</span>
                        <button
                          class="entity-link inline"
                          type="button"
                          onclick={() => onOpenEntity(reaction.target_def_name)}
                        >
                          {entityLabel(reaction.target_def_name)}
                        </button>
                      </span>
                    </li>
                  {/each}
                </ul>
              {/if}
            </section>
          </div>

          <section class="rumor-spread-section">
            <h4>Rumor Spread</h4>
            {#if round.rumorSpreads.length === 0}
              <p class="empty-note">No visible rumor movement.</p>
            {:else}
              <ul class="recap-list">
                {#each round.rumorSpreads.slice(0, 8) as spread}
                  <li>
                    <span class="recap-line">
                      <strong>{rumorSpreadTitle(spread)}</strong>
                      {#if spread.recipient}
                        <button class="entity-link inline" type="button" onclick={() => spread.recipient && onOpenEntity(spread.recipient)}>
                          {entityLabel(spread.recipient)}
                        </button>
                      {/if}
                      {#if spread.rumor}
                        <span>heard</span>
                        <button class="entity-link inline" type="button" onclick={() => spread.rumor && onOpenEntity(spread.rumor)}>
                          {entityLabel(spread.rumor)}
                        </button>
                      {/if}
                    </span>
                  </li>
                {/each}
              </ul>
            {/if}
          </section>

          <section class="rumor-spread-section">
            <h4>Background Changes</h4>
            {#if round.aggregateUpdates.length === 0}
              <p class="empty-note">No visible background drift.</p>
            {:else}
              <ul class="recap-list">
                {#each round.aggregateUpdates.slice(0, 8) as update}
                  <li>
                    <span class="recap-line">
                      <strong>{aggregateTitle(update)}</strong>
                      <button class="entity-link inline" type="button" onclick={() => onOpenEntity(update.target)}>
                        {entityLabel(update.target)}
                      </button>
                    </span>
                    {#if update.changes.length > 0}
                      <span class="subtle-inline">
                        {update.changes.length} change{update.changes.length === 1 ? "" : "s"}
                      </span>
                    {/if}
                  </li>
                {/each}
              </ul>
            {/if}
          </section>

          {#if round.changes.length > 0}
            <section class="change-section">
              <h4>Notable Changes</h4>
              <ul class="recap-list change-list">
                {#each round.changes.slice(0, 8) as change}
                  <li>
                    <span class="recap-line">
                      <button
                        class="entity-link inline"
                        type="button"
                        onclick={() => onOpenEntity(change.entity_def_name)}
                      >
                        {entityLabel(change.entity_def_name)}
                      </button>
                      <span>{changeField(change)}:</span>
                      <strong>{valueText(change.before)}</strong>
                      <span>to</span>
                      <strong>{valueText(change.after)}</strong>
                    </span>
                  </li>
                {/each}
              </ul>
            </section>
          {/if}
        </article>
      {/each}
    </div>
  {/if}
</section>

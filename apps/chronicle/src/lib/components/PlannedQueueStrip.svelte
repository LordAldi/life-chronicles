<script lang="ts">
  import type { PlannedMoment } from "../gameSession";

  export let plannedMoments: PlannedMoment[] = [];
  export let onOpenPlan: () => void | Promise<void> = () => {};
  export let onRemove: (index: number) => void | Promise<void> = () => {};
</script>

{#if plannedMoments.length > 0}
  <section class="planned-queue-strip" aria-label="Queued moments">
    <div class="queue-summary">
      <span>{plannedMoments.length}</span>
      <div>
        <strong>Queued moments</strong>
        <small>Ready for the week script</small>
      </div>
    </div>
    <div class="queue-moment-list">
      {#each plannedMoments as moment, index}
        <article class={`queue-moment moment-${moment.tone}`}>
          <span>{index + 1}</span>
          <div>
            <strong>{moment.title}</strong>
            <small>{moment.targetDisplayName} / {moment.cost}</small>
          </div>
          <button type="button" aria-label={`Remove ${moment.title}`} onclick={() => onRemove(index)}>
            Remove
          </button>
        </article>
      {/each}
    </div>
    <button class="queue-plan-button" type="button" onclick={onOpenPlan}>Open Plan</button>
  </section>
{/if}

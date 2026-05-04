<script lang="ts">
  import type { ActionFeedback } from "../gameSession";

  export let feedback: ActionFeedback | null = null;
</script>

{#if feedback}
  <aside class={`action-feedback-toast feedback-${feedback.tone}`} role="status" aria-live="polite">
    <span>Planned</span>
    <strong>{feedback.title}</strong>
    <small>{feedback.targetDisplayName} / {feedback.cost}</small>
    {#if feedback.outcome}
      <p>{feedback.outcome}</p>
    {/if}
  </aside>
{/if}

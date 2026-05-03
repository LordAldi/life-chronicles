<script lang="ts">
  import type { KnowledgePanelView } from "../api";

  export let panel: KnowledgePanelView | null = null;
</script>

<section class="knowledge-panel">
  <div class="panel-header">
    <h2>Knowledge</h2>
    {#if panel}
      <span>{panel.knownCount} known · {panel.unknownCount} unknown</span>
    {/if}
  </div>

  {#if !panel}
    <p class="empty-note">Knowledge topics are loading.</p>
  {:else if panel.topics.length === 0}
    <p class="empty-note">No knowledge topics are registered.</p>
  {:else}
    <ul class="knowledge-list">
      {#each panel.topics as topic}
        <li class:known={topic.isKnown} class="knowledge-row">
          <span>
            <strong>{topic.displayName}</strong>
            {#if topic.isKnown && topic.relatedRumor}
              <small>{topic.relatedRumor.displayName}</small>
            {/if}
          </span>
          <em>{topic.isKnown ? "Known" : "Unknown"}</em>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<script lang="ts">
  export let show = false;
  export let copy = {
    eyebrow: "Chronicle",
    title: "Opening your life",
    detail: "Checking the save, finding your character, and setting the current scene."
  };
  export let beats: string[] = [];
</script>

{#if show}
  <div class="loading-blocker" role="status" aria-live="polite" aria-busy="true">
    <div class="chronicle-loader blocker-loader">
      <div class="loader-orbit" aria-hidden="true">
        <span></span><span></span><span></span><span></span>
      </div>
      <div class="loader-copy">
        <p class="page-kicker">{copy.eyebrow}</p>
        <h2>{copy.title}</h2>
        <p>{copy.detail}</p>
      </div>
      <div class="loader-beats" aria-hidden="true">
        {#each beats as beat}
          <span>{beat}</span>
        {/each}
      </div>
    </div>
  </div>
{/if}

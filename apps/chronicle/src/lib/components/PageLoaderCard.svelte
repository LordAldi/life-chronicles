<script lang="ts">
  export let copy: { eyebrow: string; title: string; detail: string };
  export let beats: readonly string[] = [];
  export let className = "page-loader";
</script>

<div class={`chronicle-loader ${className}`} role="status" aria-live="polite">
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

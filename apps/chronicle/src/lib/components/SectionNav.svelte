<script lang="ts">
  export let sections: readonly string[] = [];
  export let activeSection = "";
  export let onSelect: (section: string) => void = () => {};
</script>

<nav class="section-nav" aria-label="Life Chronicle sections">
  {#each sections as section}
    <button
      class:active={section === activeSection}
      aria-current={section === activeSection ? "page" : undefined}
      class="section-button"
      type="button"
      onclick={() => onSelect(section)}
    >
      {section}
    </button>
  {/each}
</nav>

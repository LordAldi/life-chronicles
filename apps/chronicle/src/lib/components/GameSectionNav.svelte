<script lang="ts">
  import type { NavScreen } from "../gameUi";
  import { hrefForRoute, routeForNavScreen } from "../routes";

  export let navItems: readonly NavScreen[] = [];
  export let navMeta: Record<NavScreen, { code: string; detail: string }>;
  export let activeNavScreen: NavScreen | null = "Today";
  export let activeActorDefName = "";
</script>

<nav class="section-nav game-nav" aria-label="Life Chronicle sections">
  {#each navItems as item}
    <a
      class:active={activeNavScreen === item}
      aria-label={item}
      aria-current={activeNavScreen === item ? "page" : undefined}
      class="section-button"
      href={hrefForRoute(routeForNavScreen(item, activeActorDefName))}
    >
      <span class="nav-mark">{navMeta[item].code}</span>
      <span class="nav-copy">
        <strong>{item}</strong>
        <small>{navMeta[item].detail}</small>
      </span>
    </a>
  {/each}
</nav>

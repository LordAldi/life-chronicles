<script lang="ts">
  import type { EntityReferenceView, GameSummaryView } from "../api";

  export let activeActor: EntityReferenceView | null = null;
  export let summary: GameSummaryView | null = null;
  export let onReload: () => void | Promise<void> = () => {};
</script>

<header class="game-topbar">
  <div class="brand">
    <span class="brand-mark">LC</span>
    <div>
      <h1 class="brand-title">Life Chronicle</h1>
      <p class="brand-subtitle">{summary?.calendar.termLabel ?? "Live week"}</p>
    </div>
  </div>
  <div class="topbar-meta" aria-label="Current game state">
    <span class="hud-chip actor-chip"><small>Actor</small><strong>{activeActor?.displayName ?? "No actor"}</strong></span>
    <span class="hud-chip calendar-chip"><small>{summary?.calendar.weekLabel ?? "Week"}</small><strong>{summary?.calendar.date.label ?? "No date"}</strong></span>
    <span class="hud-chip"><small>{summary?.calendar.seasonLabel ?? "Season"}</small><strong>{summary?.calendar.dateRangeLabel ?? "?"}</strong></span>
    <button class="reload-button secondary hud-reload" type="button" onclick={onReload}>Reload</button>
  </div>
</header>

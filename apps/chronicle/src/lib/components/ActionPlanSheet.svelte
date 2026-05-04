<script lang="ts">
  import type { ActionSignalView, UiActionCardView } from "../api";

  export let action: UiActionCardView | null = null;
  export let actionCode: (action: UiActionCardView) => string = () => "AC";
  export let actionTone: (action: UiActionCardView) => string = () => "life";
  export let onClose: () => void | Promise<void> = () => {};
  export let onConfirm: (action: UiActionCardView) => void | Promise<void> = () => {};
  export let onOpenPlan: () => void | Promise<void> = () => {};

  let adding = false;
  let added = false;
  let activeKey = "";

  $: nextKey = action ? `${action.actionId}:${action.target.defName}` : "";
  $: if (nextKey !== activeKey) {
    activeKey = nextKey;
    adding = false;
    added = false;
  }

  function signalStyle(signal: ActionSignalView): string {
    return `--signal-color: ${signal.token.color};`;
  }

  function signalKindLabel(kind: string): string {
    if (kind === "cost") return "Cost";
    if (kind === "risk") return "Risk";
    if (kind === "relief") return "Relief";
    if (kind === "gain") return "Gain";
    return kind;
  }

  async function confirmAction() {
    if (!action || !action.isAvailable || adding || added) return;
    adding = true;
    await onConfirm(action);
    added = true;
    adding = false;
  }

  async function viewPlan() {
    await onClose();
    await onOpenPlan();
  }
</script>

{#if action}
  <div class="action-sheet-backdrop" role="presentation" onclick={(event) => event.target === event.currentTarget && onClose()}>
    <div class={`action-plan-sheet action-${actionTone(action)}`} role="dialog" aria-modal="true" aria-labelledby="action-sheet-title">
      <header class="action-sheet-header">
        <span class="action-rune">{actionCode(action)}</span>
        <div>
          <p class="page-kicker">Preselected move</p>
          <h3 id="action-sheet-title">{action.title}</h3>
          <span>{action.target.displayName} / {action.cost}</span>
        </div>
        <button class="secondary-action sheet-close-button" type="button" onclick={onClose}>Close</button>
      </header>

      <div class="action-sheet-body">
        {#if action.description}
          <p class="action-sheet-description">{action.description}</p>
        {/if}

        {#if action.signals.length > 0}
          <section class="action-signal-panel" aria-label="Action consequences">
            {#each action.signals as signal}
              <article class={`action-signal-chip signal-${signal.kind}`} style={signalStyle(signal)}>
                <span>{signal.token.icon}</span>
                <div>
                  <strong>{signal.label}</strong>
                  <small>{signalKindLabel(signal.kind)}</small>
                </div>
                <b>{signal.displayValue}</b>
              </article>
            {/each}
          </section>
        {:else}
          <p class="empty-note">This move has no visible stat preview yet.</p>
        {/if}

        {#if action.recommendationReason}
          <p class="action-sheet-note">{action.recommendationReason}</p>
        {:else if action.outcome}
          <p class="action-sheet-note">{action.outcome}</p>
        {/if}

        {#if action.lockedReason}
          <p class="action-sheet-lock">{action.lockedReason}</p>
        {/if}
      </div>

      <footer class="action-sheet-footer">
        {#if added}
          <div>
            <strong>Queued for this week.</strong>
            <span>{action.title} is now in your plan.</span>
          </div>
          <button type="button" onclick={viewPlan}>View Plan</button>
          <button class="secondary-action" type="button" onclick={onClose}>Keep Browsing</button>
        {:else}
          <button class="secondary-action" type="button" onclick={onClose}>Cancel</button>
          <button type="button" disabled={!action.isAvailable || adding} onclick={confirmAction}>
            {adding ? "Adding..." : "Add to Plan"}
          </button>
        {/if}
      </footer>
    </div>
  </div>
{/if}

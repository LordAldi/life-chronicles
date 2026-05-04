<script lang="ts">
  export let savePath = "";
  export let loadPath = "";
  export let saveMessage: string | null = null;
  export let debugMode = false;
  export let onSave: () => void | Promise<void> = () => {};
  export let onLoad: () => void | Promise<void> = () => {};
  export let onSetSavePath: (path: string) => void = () => {};
  export let onSetLoadPath: (path: string) => void = () => {};
  export let onSetDebugMode: (value: boolean) => void = () => {};
  export let onReturnToTitle: () => void = () => {};
</script>

<section class="options-page">
  <article class="panel">
    <h3>Save And Load</h3>
    <div class="options-grid">
      <label>
        <span>Save path</span>
        <input
          type="text"
          value={savePath}
          oninput={(event) => onSetSavePath(event.currentTarget.value)}
        />
      </label>
      <button type="button" onclick={onSave}>Save</button>
      <label>
        <span>Load path</span>
        <input
          type="text"
          value={loadPath}
          oninput={(event) => onSetLoadPath(event.currentTarget.value)}
        />
      </label>
      <button type="button" onclick={onLoad}>Load</button>
    </div>
    {#if saveMessage}
      <p class="muted">{saveMessage}</p>
    {/if}
  </article>

  <article class="panel">
    <h3>Debug</h3>
    <p class="muted">
      The old inspection APIs still exist for development, but normal play uses screen-level read models.
    </p>
    <label class="debug-toggle">
      <input
        type="checkbox"
        checked={debugMode}
        onchange={(event) => onSetDebugMode(event.currentTarget.checked)}
      />
      <span>
        <strong>Raw inspector</strong>
        <small>{debugMode ? "Enabled on entity pages" : "Hidden during normal play"}</small>
      </span>
    </label>
    <button class="secondary-action" type="button" onclick={onReturnToTitle}>Return To Title</button>
  </article>
</section>

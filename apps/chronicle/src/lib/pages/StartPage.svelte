<script lang="ts">
  import type {
    EntityReferenceView,
    GameSummaryView
  } from "../api";
  import type { StartProfile } from "../gameUi";

  export let loading = false;
  export let error: string | null = null;
  export let startLoadOpen = false;
  export let startSetupOpen = false;
  export let firstLoop: Array<{ code: string; title: string; detail: string }> = [];
  export let availableStartProfiles: StartProfile[] = [];
  export let selectedProfileId = "";
  export let preparedProfileId = "";
  export let selectedActorDefName = "";
  export let startSeed = "";
  export let startSetupMessage: string | null = null;
  export let loadPath = "";
  export let summary: GameSummaryView | null = null;
  export let selectedStartProfile: () => StartProfile;
  export let onStartNewChronicle: () => void | Promise<void> = () => {};
  export let onSelectStartProfile: (profileId: string) => void = () => {};
  export let onPrepareSelectedProfile: () => void | Promise<void> = () => {};
  export let onBeginSelectedChronicle: () => void | Promise<void> = () => {};
  export let onLoadExistingSave: () => void | Promise<void> = () => {};
  export let label: (value: string) => string = (value) => value;
  export let entityCode: (entity: EntityReferenceView) => string = () => "EN";
</script>

<main class="app-shell game-shell start-shell">
  <section class="start-screen" aria-busy={loading}>
    <article class="start-hero">
      <div class="start-hero-copy">
        <p class="page-kicker">New Chronicle</p>
        <h1>Step into the week.</h1>
        <p>
          Northbridge is already moving: classes, friendships, rumors, and pressure all waiting
          for your first choice.
        </p>
      </div>
      <div class="start-actions">
        <button type="button" disabled={loading} onclick={onStartNewChronicle}>
          {loading ? "Opening..." : startSetupOpen ? "Refresh Choices" : "Start New Chronicle"}
        </button>
        <button class="secondary-action" type="button" onclick={() => (startLoadOpen = !startLoadOpen)}>
          Load Save
        </button>
      </div>
      {#if error}
        <div class="message error">{error}</div>
      {/if}
    </article>

    <aside class="start-panel">
      <div class="panel-header">
        <div>
          <p class="page-kicker">First Loop</p>
          <h2>From start to fallout</h2>
        </div>
      </div>
      <div class="start-flow">
        {#each firstLoop as step}
          <div class="flow-step">
            <span>{step.code}</span>
            <div>
              <strong>{step.title}</strong>
              <p>{step.detail}</p>
            </div>
          </div>
        {/each}
      </div>

      {#if startSetupOpen}
        <div class="start-choice-panel">
          <div class="panel-header">
            <div>
              <p class="page-kicker">Choose Profile</p>
              <h3>What kind of chronicle?</h3>
            </div>
          </div>
          <div class="start-profile-grid">
            {#each availableStartProfiles as profile}
              <button
                class:active={selectedProfileId === profile.id}
                aria-pressed={selectedProfileId === profile.id}
                class={`start-profile-card profile-${profile.tone}`}
                type="button"
                onclick={() => onSelectStartProfile(profile.id)}
              >
                <span>{profile.icon}</span>
                <div>
                  <strong>{profile.displayName}</strong>
                  <small>{profile.meta}</small>
                  <p>{profile.tagline}</p>
                  <em>{profile.details.join(" / ")}</em>
                </div>
              </button>
            {/each}
          </div>
          {#if selectedStartProfile().kind === "generated"}
            <label class="start-seed-field">
              <span>Seed</span>
              <input type="text" bind:value={startSeed} />
            </label>
          {/if}
          <button type="button" disabled={loading} onclick={onPrepareSelectedProfile}>
            {loading
              ? "Preparing..."
              : preparedProfileId === selectedProfileId
                ? "Profile Ready"
                : "Prepare Profile"}
          </button>
          {#if startSetupMessage}
            <p class="muted">{startSetupMessage}</p>
          {/if}

          {#if preparedProfileId === selectedProfileId && summary}
            <div class="start-character-panel">
              <div class="panel-header">
                <div>
                  <p class="page-kicker">Choose Character</p>
                  <h3>Who will you play?</h3>
                </div>
              </div>
              <div class="start-actor-grid">
                {#each summary.playableActors as actor}
                  <button
                    class:active={selectedActorDefName === actor.defName}
                    aria-pressed={selectedActorDefName === actor.defName}
                    class="start-actor-card"
                    type="button"
                    onclick={() => (selectedActorDefName = actor.defName)}
                  >
                    <span>{entityCode(actor)}</span>
                    <strong>{actor.displayName}</strong>
                    <small>{label(actor.kind)}</small>
                  </button>
                {/each}
              </div>
              <button type="button" disabled={!selectedActorDefName || loading} onclick={onBeginSelectedChronicle}>
                Begin Chronicle
              </button>
            </div>
          {/if}
        </div>
      {/if}

      {#if startLoadOpen}
        <div class="start-load-panel">
          <label>
            <span>Save path</span>
            <input type="text" bind:value={loadPath} />
          </label>
          <button type="button" disabled={loading} onclick={onLoadExistingSave}>
            {loading ? "Loading..." : "Load Chronicle"}
          </button>
        </div>
      {/if}
    </aside>
  </section>
</main>

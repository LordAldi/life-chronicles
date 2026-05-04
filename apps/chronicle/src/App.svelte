<script lang="ts">
  import {
    generateWorld,
    loadGame,
    loadSave,
    startProfiles,
    type EntityReferenceView,
    type GameSummaryView
  } from "./lib/api";
  import GameShell from "./lib/GameShell.svelte";
  import {
    entityCode,
    firstLoop,
    label,
    loadingBeats,
    startProfileFromView,
    type StartProfile
  } from "./lib/gameUi";
  import LoadingBlocker from "./lib/pages/LoadingBlocker.svelte";
  import StartPage from "./lib/pages/StartPage.svelte";

  let summary: GameSummaryView | null = null;
  let activeActor: EntityReferenceView | null = null;
  let hasEnteredGame = false;
  let initialShowFirstLoop = true;
  let startLoadOpen = false;
  let startSetupOpen = false;
  let availableStartProfiles: StartProfile[] = [];
  let selectedProfileId = "";
  let preparedProfileId = "";
  let selectedActorDefName = "";
  let startSeed = "northbridge-001";
  let startSetupMessage: string | null = null;
  let loading = false;
  let error: string | null = null;
  let savePath = "saves/week0.json";
  let loadPath = "saves/week1.json";

  function errorMessage(value: unknown): string {
    const apiError = value as { code?: string; message?: string };
    return apiError?.message
      ? `${apiError.code ?? "error"}: ${apiError.message}`
      : value instanceof Error
        ? value.message
        : String(value);
  }

  function defaultSavePath(currentSummary = summary): string {
    return `saves/week${currentSummary?.clock.week ?? 0}.json`;
  }

  function selectedStartProfile(): StartProfile {
    return (
      availableStartProfiles.find((profile) => profile.id === selectedProfileId) ??
      availableStartProfiles[0] ?? {
        id: "",
        displayName: "Chronicle",
        kind: "story",
        icon: "LC",
        tone: "story",
        tagline: "Choose a profile to begin.",
        meta: "Story",
        details: ["No profiles loaded"],
        source: {
          profileId: "",
          displayName: "Chronicle",
          kind: "story"
        }
      }
    );
  }

  function playableActorByDef(defName: string): EntityReferenceView | null {
    return summary?.playableActors.find((actor) => actor.defName === defName) ?? null;
  }

  async function loadStartProfiles() {
    const catalog = await startProfiles();
    availableStartProfiles = catalog.profiles.map(startProfileFromView);
    if (!availableStartProfiles.some((profile) => profile.id === selectedProfileId)) {
      selectedProfileId = availableStartProfiles[0]?.id ?? "";
    }
  }

  function selectStartProfile(profileId: string) {
    selectedProfileId = profileId;
    preparedProfileId = "";
    selectedActorDefName = "";
    startSetupMessage = null;
    summary = null;
    activeActor = null;
  }

  async function startNewChronicle() {
    loading = true;
    error = null;
    try {
      await loadStartProfiles();
      summary = null;
      activeActor = null;
      preparedProfileId = "";
      selectedActorDefName = "";
      startSetupMessage = null;
      startSetupOpen = true;
      startLoadOpen = false;
    } catch (caught) {
      error = errorMessage(caught);
    } finally {
      loading = false;
    }
  }

  async function prepareSelectedProfile() {
    const profile = selectedStartProfile();
    if (!profile.id) {
      error = "No start profile is available.";
      return;
    }
    loading = true;
    error = null;
    startSetupMessage = null;
    try {
      if (profile.kind === "generated") {
        const seed = startSeed.trim() || "northbridge-001";
        const result = await generateWorld({
          profileId: profile.generationProfileId ?? profile.id,
          seed,
          dataRoot: profile.loadDataRoot ?? undefined
        });
        summary = result.summary;
        savePath = result.saveSummary.path ?? defaultSavePath(summary);
        loadPath = result.saveSummary.path ?? loadPath;
        startSetupMessage = `${result.report.profileDisplayName} generated with seed ${result.report.seed}.`;
      } else {
        summary = await loadGame(profile.loadDataRoot ?? undefined);
        savePath = defaultSavePath(summary);
        startSetupMessage = profile.summary ?? `${profile.displayName} ready.`;
      }
      preparedProfileId = profile.id;
      selectedActorDefName =
        summary.playableActors.find((actor) => actor.defName === profile.defaultActorDefName)
          ?.defName ??
        summary.playableActors[0]?.defName ??
        "";
    } catch (caught) {
      error = errorMessage(caught);
    } finally {
      loading = false;
    }
  }

  async function beginSelectedChronicle() {
    const selectedActor = playableActorByDef(selectedActorDefName) ?? summary?.playableActors[0] ?? null;
    if (!summary || !selectedActor) {
      error = "No playable character is available.";
      return;
    }
    activeActor = selectedActor;
    hasEnteredGame = true;
    initialShowFirstLoop = true;
    savePath = defaultSavePath(summary);
  }

  async function loadExistingSave() {
    loading = true;
    error = null;
    try {
      summary = await loadSave(loadPath);
      activeActor = summary.playableActors[0] ?? null;
      selectedActorDefName = activeActor?.defName ?? "";
      hasEnteredGame = Boolean(activeActor);
      initialShowFirstLoop = false;
      savePath = defaultSavePath(summary);
      if (!activeActor) {
        error = "No playable character is available.";
      }
    } catch (caught) {
      error = errorMessage(caught);
    } finally {
      loading = false;
    }
  }

  function returnToTitle() {
    hasEnteredGame = false;
    startLoadOpen = false;
    startSetupOpen = false;
    selectedActorDefName = activeActor?.defName ?? "";
    preparedProfileId = "";
    startSetupMessage = null;
    error = null;
  }

  function loadingCopy() {
    const profile = selectedStartProfile();
    if (profile.kind === "generated") {
      return {
        eyebrow: "World Seed",
        title: `Building ${profile.displayName}`,
        detail: profile.tagline
      };
    }
    return {
      eyebrow: "Chronicle",
      title: "Opening your life",
      detail: "Checking the save, finding your character, and setting the current scene."
    };
  }
</script>

<svelte:head>
  <title>Life Chronicle</title>
</svelte:head>

{#if hasEnteredGame && summary && activeActor}
  <GameShell
    initialSummary={summary}
    initialActiveActor={activeActor}
    {initialShowFirstLoop}
    onReturnToTitle={returnToTitle}
  />
{:else}
  <div inert={loading}>
    <StartPage
      {loading}
      {error}
      {firstLoop}
      {availableStartProfiles}
      {preparedProfileId}
      {startSetupMessage}
      {summary}
      {selectedStartProfile}
      {label}
      {entityCode}
      bind:startLoadOpen
      bind:startSetupOpen
      bind:selectedProfileId
      bind:selectedActorDefName
      bind:startSeed
      bind:loadPath
      onStartNewChronicle={startNewChronicle}
      onSelectStartProfile={selectStartProfile}
      onPrepareSelectedProfile={prepareSelectedProfile}
      onBeginSelectedChronicle={beginSelectedChronicle}
      onLoadExistingSave={loadExistingSave}
    />
  </div>

  <LoadingBlocker show={loading} copy={loadingCopy()} beats={loadingBeats} />
{/if}

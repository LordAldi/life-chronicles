<script lang="ts">
  import { onMount } from "svelte";
  import ChronicleRecap from "./lib/components/ChronicleRecap.svelte";
  import EntityDetailSheet from "./lib/components/EntityDetailSheet.svelte";
  import EntityDirectoryList from "./lib/components/EntityDirectoryList.svelte";
  import KnowledgeTopicList from "./lib/components/KnowledgeTopicList.svelte";
  import PlannerActionChooser from "./lib/components/PlannerActionChooser.svelte";
  import SectionNav from "./lib/components/SectionNav.svelte";
  import WeeklyPlanDraft from "./lib/components/WeeklyPlanDraft.svelte";
  import {
    entityDirectory,
    entityPanel,
    gameSummary,
    knowledge,
    loadGame,
    loadSave,
    planActionMenu,
    planPreview,
    resolveWeek,
    saveGame,
    smokeInitialResolution,
    isSmokeMode,
    type ActionMenuEntryInspectionView,
    type ActionMenuPanelView,
    type ApiErrorView,
    type DraftPlanPick,
    type EntityDirectoryView,
    type EntityPanelView,
    type EntityReferenceView,
    type GameSummaryView,
    type JsonValue,
    type KnowledgePanelView,
    type SaveSummaryView,
    type WeekResolutionReportView,
    type WeeklyPlanReportView
  } from "./lib/api";

  const sections = ["Now", "Self", "People", "Places", "Plan", "Story"] as const;
  type Section = (typeof sections)[number];
  const plannerGroups = ["People", "Places", "Clubs", "Subjects", "Rumors"] as const;
  type PlannerGroup = (typeof plannerGroups)[number];

  const peopleFilters = [
    { value: "all", label: "All" },
    { value: "student", label: "Students" },
    { value: "staff", label: "Staff" },
    { value: "club", label: "Clubs" }
  ];

  let activeSection: Section = "Now";
  let summary: GameSummaryView | null = null;
  let activeActor: EntityReferenceView | null = null;
  let selfPanel: EntityPanelView | null = null;
  let knowledgePanel: KnowledgePanelView | null = null;
  let planReport: WeeklyPlanReportView | null = null;
  let peopleDirectory: EntityDirectoryView | null = null;
  let placesDirectory: EntityDirectoryView | null = null;
  let rumorDirectory: EntityDirectoryView | null = null;
  let subjectDirectory: EntityDirectoryView | null = null;
  let selectedPersonDefName: string | null = null;
  let selectedPlaceDefName: string | null = null;
  let selectedPersonPanel: EntityPanelView | null = null;
  let selectedPlacePanel: EntityPanelView | null = null;
  let plannerTargetGroup: PlannerGroup = "People";
  let plannerSearch = "";
  let selectedPlanTargetDefName: string | null = null;
  let selectedPlanActionId: string | null = null;
  let plannerActionMenu: ActionMenuPanelView | null = null;
  let plannerLoading = false;
  let plannerError: string | null = null;
  let resolveError: string | null = null;
  let resolving = false;
  let draftPicks: DraftPlanPick[] = [];
  let lastResolution: WeekResolutionReportView | null = null;
  let savePath = "saves/week0.json";
  let loadPath = "saves/week1.json";
  let saveStatus: SaveSummaryView | null = null;
  let persistenceLoading = false;
  let persistenceMessage: string | null = null;
  let persistenceError: string | null = null;
  let peopleSearch = "";
  let placeSearch = "";
  let peopleFilter = "all";
  let loading = true;
  let detailLoading = false;
  let error: string | null = null;
  let detailError: string | null = null;

  function errorMessage(value: unknown): string {
    const apiError = value as Partial<ApiErrorView>;
    if (apiError?.message) {
      return `${apiError.code ?? "error"}: ${apiError.message}`;
    }
    return value instanceof Error ? value.message : String(value);
  }

  function setSection(section: string) {
    activeSection = section as Section;
  }

  function defaultSavePath(clock = summary?.clock): string {
    return `saves/week${clock?.week ?? 0}.json`;
  }

  function resolveDisabledReason(): string {
    if (draftPicks.length === 0) {
      return "Add at least one weekly pick before resolving.";
    }
    if (!planReport?.isValid) {
      return "Fix the plan errors before resolving.";
    }
    return "Resolving commits the draft to the Rust-owned world and opens the Chronicle recap.";
  }

  function jsonObject(value: JsonValue | undefined): Record<string, JsonValue> {
    if (value && typeof value === "object" && !Array.isArray(value)) {
      return value;
    }
    return {};
  }

  function componentData(panel: EntityPanelView | null, componentName: string) {
    const component = panel?.entity.components.find((item) => item.componentName === componentName);
    return jsonObject(component?.data);
  }

  function fieldText(panel: EntityPanelView | null, componentName: string, field: string) {
    const value = componentData(panel, componentName)[field];
    if (Array.isArray(value)) {
      return value.join(", ");
    }
    if (value && typeof value === "object") {
      return JSON.stringify(value);
    }
    if (value === null || value === undefined) {
      return "Unknown";
    }
    return String(value);
  }

  function chooseDefault(
    current: string | null,
    directory: EntityDirectoryView,
    preferred: string[]
  ): string | null {
    if (current && directory.entries.some((entry) => entry.entity.defName === current)) {
      return current;
    }
    for (const defName of preferred) {
      if (directory.entries.some((entry) => entry.entity.defName === defName)) {
        return defName;
      }
    }
    return directory.entries[0]?.entity.defName ?? null;
  }

  async function loadSelectedPerson(defName: string | null) {
    selectedPersonDefName = defName;
    selectedPersonPanel = null;
    if (!defName || !activeActor) {
      return;
    }
    detailLoading = true;
    detailError = null;
    try {
      selectedPersonPanel = await entityPanel({
        entityDefName: defName,
        actorContext: activeActor.defName,
        knownOnly: true
      });
    } catch (caught) {
      detailError = errorMessage(caught);
    } finally {
      detailLoading = false;
    }
  }

  async function loadSelectedPlace(defName: string | null) {
    selectedPlaceDefName = defName;
    selectedPlacePanel = null;
    if (!defName || !activeActor) {
      return;
    }
    detailLoading = true;
    detailError = null;
    try {
      selectedPlacePanel = await entityPanel({
        entityDefName: defName,
        actorContext: activeActor.defName,
        knownOnly: true
      });
    } catch (caught) {
      detailError = errorMessage(caught);
    } finally {
      detailLoading = false;
    }
  }

  function selectPlannerGroup(group: string) {
    plannerTargetGroup = group as PlannerGroup;
    plannerSearch = "";
    selectedPlanTargetDefName = null;
    selectedPlanActionId = null;
    plannerActionMenu = null;
    plannerError = null;
  }

  async function refreshPlanReport() {
    if (!activeActor) {
      return;
    }
    planReport = await planPreview({
      actorDefName: activeActor.defName,
      picks: draftPicks
    });
  }

  async function loadPlanActionMenu(defName: string | null) {
    selectedPlanTargetDefName = defName;
    selectedPlanActionId = null;
    plannerActionMenu = null;
    if (!defName || !activeActor) {
      return;
    }
    plannerLoading = true;
    plannerError = null;
    try {
      plannerActionMenu = await planActionMenu({
        actorDefName: activeActor.defName,
        targetDefName: defName,
        priorPicks: draftPicks,
        knownOnly: true,
        availableOnly: false
      });
    } catch (caught) {
      plannerError = errorMessage(caught);
    } finally {
      plannerLoading = false;
    }
  }

  async function refreshPlannerAfterDraftChange() {
    try {
      resolveError = null;
      await refreshPlanReport();
      if (selectedPlanTargetDefName) {
        await loadPlanActionMenu(selectedPlanTargetDefName);
      }
    } catch (caught) {
      plannerError = errorMessage(caught);
    }
  }

  async function addDraftAction(entry: ActionMenuEntryInspectionView) {
    if (!selectedPlanTargetDefName || !entry.isAvailable) {
      return;
    }
    selectedPlanActionId = entry.actionId;
    draftPicks = [
      ...draftPicks,
      {
        actionId: entry.actionId,
        targetDefName: selectedPlanTargetDefName
      }
    ];
    await refreshPlannerAfterDraftChange();
  }

  async function resolveDraftWeek() {
    if (!activeActor || !planReport?.isValid || draftPicks.length === 0) {
      return;
    }
    resolving = true;
    resolveError = null;
    try {
      const report = await resolveWeek({
        actorDefName: activeActor.defName,
        picks: draftPicks
      });
      lastResolution = report;
      draftPicks = [];
      savePath = defaultSavePath(report.finalClock);
      loadPath = savePath;
      summary = await gameSummary();
      activeActor = summary.playableActors[0] ?? null;
      if (activeActor) {
        await refreshBrowserData();
      }
      activeSection = "Story";
    } catch (caught) {
      resolveError = errorMessage(caught);
    } finally {
      resolving = false;
    }
  }

  async function saveCurrentGame() {
    persistenceLoading = true;
    persistenceError = null;
    persistenceMessage = null;
    try {
      saveStatus = await saveGame(savePath);
      persistenceMessage = `Saved week ${saveStatus.clock.week} to ${saveStatus.path ?? savePath}.`;
      loadPath = saveStatus.path ?? savePath;
    } catch (caught) {
      persistenceError = errorMessage(caught);
    } finally {
      persistenceLoading = false;
    }
  }

  async function loadSavedGame() {
    persistenceLoading = true;
    persistenceError = null;
    persistenceMessage = null;
    try {
      summary = await loadSave(loadPath);
      activeActor = summary.playableActors[0] ?? null;
      draftPicks = [];
      lastResolution = null;
      saveStatus = null;
      savePath = loadPath || defaultSavePath(summary.clock);
      selectedPlanTargetDefName = null;
      selectedPlanActionId = null;
      plannerActionMenu = null;
      if (activeActor) {
        await refreshBrowserData();
      }
      persistenceMessage = `Loaded ${loadPath}.`;
      activeSection = "Now";
    } catch (caught) {
      persistenceError = errorMessage(caught);
    } finally {
      persistenceLoading = false;
    }
  }

  async function removeDraftPick(index: number) {
    draftPicks = draftPicks.filter((_, pickIndex) => pickIndex !== index);
    await refreshPlannerAfterDraftChange();
  }

  async function moveDraftPick(index: number, direction: -1 | 1) {
    const nextIndex = index + direction;
    if (nextIndex < 0 || nextIndex >= draftPicks.length) {
      return;
    }
    const next = [...draftPicks];
    [next[index], next[nextIndex]] = [next[nextIndex], next[index]];
    draftPicks = next;
    await refreshPlannerAfterDraftChange();
  }

  async function refreshBrowserData() {
    if (!activeActor) {
      return;
    }

    const actorDefName = activeActor.defName;
    const [self, known, plan, people, places, rumors, subjects] = await Promise.all([
      entityPanel({ entityDefName: actorDefName, actorContext: actorDefName, knownOnly: true }),
      knowledge({ actorDefName }),
      planPreview({ actorDefName, picks: draftPicks }),
      entityDirectory({
        actorContext: actorDefName,
        knownOnly: true,
        tags: ["student", "staff", "club"],
        kinds: ["player", "student", "generic"]
      }),
      entityDirectory({
        actorContext: actorDefName,
        knownOnly: true,
        tags: ["location"],
        kinds: ["location"]
      }),
      entityDirectory({
        actorContext: actorDefName,
        knownOnly: true,
        tags: ["rumor"],
        kinds: ["rumor"]
      }),
      entityDirectory({
        actorContext: actorDefName,
        knownOnly: true,
        tags: ["subject"],
        kinds: ["subject"]
      })
    ]);

    selfPanel = self;
    knowledgePanel = known;
    planReport = plan;
    peopleDirectory = people;
    placesDirectory = places;
    rumorDirectory = rumors;
    subjectDirectory = subjects;
    selectedPlanTargetDefName = chooseDefault(selectedPlanTargetDefName, people, [
      "Actor_Aki",
      "Actor_Kenji"
    ]);

    await Promise.all([
      loadSelectedPerson(chooseDefault(selectedPersonDefName, people, ["Actor_Aki", "Actor_Kenji"])),
      loadSelectedPlace(chooseDefault(selectedPlaceDefName, places, ["Zone_Courtyard", "Zone_Library"])),
      loadPlanActionMenu(selectedPlanTargetDefName)
    ]);
  }

  async function refreshSummary(forceReload = false) {
    loading = true;
    error = null;
    detailError = null;
    try {
      if (isSmokeMode && !lastResolution) {
        lastResolution = smokeInitialResolution();
      }
      summary = forceReload ? await loadGame() : await gameSummary();
      activeActor = summary.playableActors[0] ?? null;
      savePath = defaultSavePath(summary.clock);
      if (forceReload) {
        draftPicks = [];
        lastResolution = smokeInitialResolution();
        saveStatus = null;
      }
      if (activeActor) {
        await refreshBrowserData();
      }
    } catch (caught) {
      error = errorMessage(caught);
    } finally {
      loading = false;
    }
  }

  function registryMetrics(summary: GameSummaryView) {
    return [
      ["Entities", summary.entityCount],
      ["Actions", summary.actionCount],
      ["Components", summary.components.length],
      ["Templates", summary.templates.length],
      ["Events", summary.events.length],
      ["Knowledge Topics", summary.knowledge.length]
    ];
  }

  $: knownRumorCount = rumorDirectory?.entries.length ?? 0;
  $: activeLocation = selfPanel?.entity.parentLocation?.displayName ?? "Unknown";
  $: studentState = componentData(selfPanel, "StudentState");
  $: academics = componentData(selfPanel, "Academics");
  $: canResolveDraft = Boolean(planReport?.isValid && draftPicks.length > 0 && !resolving);
  $: plannerTargetEntries =
    plannerTargetGroup === "People"
      ? (peopleDirectory?.entries ?? []).filter((entry) => !entry.tags.includes("club"))
      : plannerTargetGroup === "Places"
        ? (placesDirectory?.entries ?? [])
        : plannerTargetGroup === "Clubs"
          ? (peopleDirectory?.entries ?? []).filter((entry) => entry.tags.includes("club"))
          : plannerTargetGroup === "Subjects"
            ? (subjectDirectory?.entries ?? [])
            : (rumorDirectory?.entries ?? []);

  onMount(() => {
    void refreshSummary();
  });
</script>

<main class="app-shell">
  <header class="topbar">
    <div class="brand">
      <h1 class="brand-title">Life Chronicle</h1>
      <p class="brand-subtitle">A living record of choices, places, and ripples.</p>
    </div>
    <div class="topbar-meta">
      <span>{activeActor?.displayName ?? "No actor"}</span>
      <span>Week {summary?.clock.week ?? "--"}</span>
      <span>Tick {summary?.clock.tick ?? "--"}</span>
      <button class="reload-button" onclick={() => refreshSummary(true)} disabled={loading}>
        Reload Core
      </button>
    </div>
  </header>

  <section class="persistence-strip" aria-label="Save and load">
    <label>
      <span>Save</span>
      <input
        type="text"
        aria-label="Save path"
        value={savePath}
        oninput={(event) => (savePath = (event.currentTarget as HTMLInputElement).value)}
      />
    </label>
    <button
      type="button"
      title="Save the current runtime world"
      onclick={saveCurrentGame}
      disabled={persistenceLoading || !savePath}
    >
      Save
    </button>
    <label>
      <span>Load</span>
      <input
        type="text"
        aria-label="Load path"
        value={loadPath}
        oninput={(event) => (loadPath = (event.currentTarget as HTMLInputElement).value)}
      />
    </label>
    <button
      type="button"
      title="Load a saved runtime world"
      onclick={loadSavedGame}
      disabled={persistenceLoading || !loadPath}
    >
      Load
    </button>
    {#if persistenceLoading}
      <span class="persistence-note" aria-live="polite">Working...</span>
    {/if}
    {#if saveStatus}
      <span class="persistence-note">
        v{saveStatus.saveVersion} | week {saveStatus.clock.week} | {saveStatus.entityCount} entities
      </span>
    {/if}
    {#if persistenceMessage}
      <span class="persistence-note">{persistenceMessage}</span>
    {/if}
    {#if persistenceError}
      <span class="persistence-note error-text">{persistenceError}</span>
    {/if}
  </section>

  <div class="layout">
    <SectionNav {sections} {activeSection} onSelect={setSection} />

    <section class="page">
      {#if loading}
        <div class="message">Loading the chronicle...</div>
      {:else if error}
        <div class="message error">{error}</div>
      {:else if !summary || !activeActor}
        <div class="message">No playable actor is available.</div>
      {:else}
        {#if activeSection === "Now"}
          <div class="chronicle-page">
            <p class="page-kicker">Now</p>
            <h2 class="page-title">This week at Northbridge</h2>
              <p class="page-note">
              You are following {activeActor.displayName}. The Chronicle shows what the current
              actor can safely know, plan, and remember.
            </p>

            <div class="status-row">
              <div class="status-chip">
                <span class="chip-label">Week</span>
                <span class="chip-value">{summary.clock.week}</span>
              </div>
              <div class="status-chip">
                <span class="chip-label">Location</span>
                <span class="chip-value">{activeLocation}</span>
              </div>
              <div class="status-chip">
                <span class="chip-label">Energy</span>
                <span class="chip-value">{studentState.energy ?? "?"}</span>
              </div>
              <div class="status-chip">
                <span class="chip-label">Stress</span>
                <span class="chip-value">{studentState.stress ?? "?"}</span>
              </div>
              <div class="status-chip">
                <span class="chip-label">Known Rumors</span>
                <span class="chip-value">{knownRumorCount}</span>
              </div>
            </div>

            <div class="panel-grid">
              <article class="panel">
                <h2>Immediate State</h2>
                <ul class="metric-list">
                  <li class="metric-item"><span>Math</span><strong>{academics.math ?? "?"}</strong></li>
                  <li class="metric-item"><span>Science</span><strong>{academics.science ?? "?"}</strong></li>
                  <li class="metric-item"><span>Literature</span><strong>{academics.literature ?? "?"}</strong></li>
                  <li class="metric-item"><span>Profile</span><strong>{fieldText(selfPanel, "StudentProfile", "traits")}</strong></li>
                </ul>
              </article>

              <article class="panel">
                <h2>World At A Glance</h2>
                <ul class="metric-list">
                  {#each registryMetrics(summary) as [label, value]}
                    <li class="metric-item">
                      <span>{label}</span>
                      <strong>{value}</strong>
                    </li>
                  {/each}
                </ul>
              </article>
            </div>
          </div>
        {:else if activeSection === "Self"}
          <div class="chronicle-page two-column-page">
            <div>
              <p class="page-kicker">Self</p>
              <h2 class="page-title">{activeActor.displayName}</h2>
              <p class="page-note">Identity, state, knowledge, and relationships from the active actor's view.</p>
              <KnowledgeTopicList panel={knowledgePanel} />
            </div>
            <EntityDetailSheet panel={selfPanel} />
          </div>
        {:else if activeSection === "People"}
          <div class="chronicle-page browser-page">
            <div>
              <p class="page-kicker">People</p>
              <h2 class="page-title">Classmates, Staff, And Groups</h2>
              <p class="page-note">Browse visible people and groups, then preview what the active actor can do with them.</p>
            </div>
            <div class="browser-grid">
              <EntityDirectoryList
                title="People"
                entries={peopleDirectory?.entries ?? []}
                selectedDefName={selectedPersonDefName}
                search={peopleSearch}
                filter={peopleFilter}
                filterOptions={peopleFilters}
                emptyText="No visible people match this filter."
                onSearch={(value) => (peopleSearch = value)}
                onFilter={(value) => (peopleFilter = value)}
                onSelect={loadSelectedPerson}
              />
              <EntityDetailSheet panel={selectedPersonPanel} loading={detailLoading} error={detailError} />
            </div>
          </div>
        {:else if activeSection === "Places"}
          <div class="chronicle-page browser-page">
            <div>
              <p class="page-kicker">Places</p>
              <h2 class="page-title">Campus</h2>
              <p class="page-note">Open locations to see who is there, how they connect, and what actions they offer.</p>
            </div>
            <div class="browser-grid">
              <EntityDirectoryList
                title="Places"
                entries={placesDirectory?.entries ?? []}
                selectedDefName={selectedPlaceDefName}
                search={placeSearch}
                filter="all"
                emptyText="No visible places match this search."
                onSearch={(value) => (placeSearch = value)}
                onSelect={loadSelectedPlace}
              />
              <EntityDetailSheet panel={selectedPlacePanel} loading={detailLoading} error={detailError} />
            </div>
          </div>
        {:else if activeSection === "Plan"}
          <div class="chronicle-page planner-page">
            <p class="page-kicker">Plan</p>
            <h2 class="page-title">Build This Week</h2>
            <p class="page-note">
              Choose a target, add available actions, then let the core validate every slot.
              This draft does not resolve the week or change the saved world.
            </p>
            <div class="planner-grid">
              <section class="planner-targets">
                <div class="filter-row" aria-label="Plan target groups">
                  {#each plannerGroups as group}
                    <button
                      class:active={plannerTargetGroup === group}
                      class="filter-button"
                      type="button"
                      onclick={() => selectPlannerGroup(group)}
                    >
                      {group}
                    </button>
                  {/each}
                </div>
                <EntityDirectoryList
                  title={`${plannerTargetGroup} Targets`}
                  entries={plannerTargetEntries}
                  selectedDefName={selectedPlanTargetDefName}
                  search={plannerSearch}
                  filter="all"
                  emptyText="No visible targets in this group."
                  onSearch={(value) => (plannerSearch = value)}
                  onSelect={loadPlanActionMenu}
                />
              </section>

              <section class="planner-choice">
                <PlannerActionChooser
                  actionMenu={plannerActionMenu}
                  selectedActionId={selectedPlanActionId}
                  loading={plannerLoading}
                  error={plannerError}
                  onSelect={(actionId) => (selectedPlanActionId = actionId)}
                  onAdd={addDraftAction}
                />
              </section>
            </div>

            <WeeklyPlanDraft
              report={planReport}
              {draftPicks}
              onRemove={removeDraftPick}
              onMoveUp={(index) => moveDraftPick(index, -1)}
              onMoveDown={(index) => moveDraftPick(index, 1)}
            />

            <section class="resolve-panel">
              <button
                type="button"
                title={resolveDisabledReason()}
                onclick={resolveDraftWeek}
                disabled={!canResolveDraft}
              >
                {resolving ? "Resolving..." : "Resolve Week"}
              </button>
              {#if resolveError}
                <p class="error-text">{resolveError}</p>
              {:else}
                <p class="muted">{resolveDisabledReason()}</p>
              {/if}
            </section>
          </div>
        {:else if activeSection === "Story"}
          <div class="chronicle-page two-column-page">
            <div>
              <p class="page-kicker">Story</p>
              <h2 class="page-title">Rumors And Recaps</h2>
              <p class="page-note">
                Known rumors and the latest resolved week collect here.
              </p>
              <KnowledgeTopicList panel={knowledgePanel} />
            </div>
            <section class="panel">
              <div class="panel-header">
                <h2>Known Rumors</h2>
                <span>{knownRumorCount} visible</span>
              </div>
              {#if knownRumorCount === 0}
                <p class="empty-note">No rumor details are known yet.</p>
              {:else}
                <ul class="actor-list">
                  {#each rumorDirectory?.entries ?? [] as entry}
                    <li class="actor-item">
                      <strong>{entry.entity.displayName}</strong>
                      <span class="muted">{entry.entity.kind}</span>
                    </li>
                  {/each}
                </ul>
              {/if}
              <ChronicleRecap resolution={lastResolution} />
            </section>
          </div>
        {/if}
      {/if}
    </section>
  </div>
</main>

<svelte:head>
  <title>Life Chronicle</title>
</svelte:head>

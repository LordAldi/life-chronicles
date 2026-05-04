<script lang="ts">
  import type {
    EntityPageView,
    EntityPanelView,
    GoalHookView,
    UiActionCardView,
    UiEntityLinkView,
    UiTokenView
  } from "../api";
  import ActionPlanSheet from "../components/ActionPlanSheet.svelte";
  import { goalConsequenceText, goalDeadlineLabel } from "../gameUi";

  export let entityPage: EntityPageView;
  export let debugMode = false;
  export let debugPanelOpen = false;
  export let debugLoading = false;
  export let debugPanel: EntityPanelView | null = null;
  export let label: (value: string) => string = (value) => value;
  export let entityCode: (entity: UiEntityLinkView) => string = () => "EN";
  export let actionCode: (action: UiActionCardView) => string = () => "AC";
  export let actionTone: (action: UiActionCardView) => string = () => "life";
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let statPercent: (value: number | null | undefined) => number = () => 50;
  export let meterStyle: (percent: number) => string = () => "";
  export let sourceContext: string | null = null;
  export let onBack: () => void | Promise<void> = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onAddAction: (action: UiActionCardView) => void | Promise<void> = () => {};
  export let onOpenPlan: () => void | Promise<void> = () => {};
  export let onToggleDebugPanel: () => void | Promise<void> = () => {};

  let selectedAction: UiActionCardView | null = null;

  function pageKindLabel(kind: string): string {
    if (kind === "person") return "Character Dossier";
    if (kind === "place") return "Location Board";
    if (kind === "rumor") return "Rumor File";
    if (kind === "subject") return "Study File";
    if (kind === "group") return "Group Dossier";
    return "Entity File";
  }

  function primaryGoalAction(goal: GoalHookView): UiActionCardView | null {
    return goal.actions.find((action) => action.isAvailable) ?? goal.actions[0] ?? null;
  }

  function tokenStyle(token: UiTokenView): string {
    return `--signal-color: ${token.color};`;
  }

  function signalFill(value: number, max?: number | null): string {
    const ceiling = max && max > 0 ? max : 100;
    const percent = Math.max(0, Math.min(100, (value / ceiling) * 100));
    return `--signal-fill: ${percent}%;`;
  }

  function openActionSheet(action: UiActionCardView) {
    selectedAction = action;
  }

  function closeActionSheet() {
    selectedAction = null;
  }
</script>

<section class="entity-game-page">
  <div class="entity-page-toolbar">
    <button class="secondary-action entity-back-button" type="button" onclick={onBack}>
      {sourceContext ? `Back to ${sourceContext}` : "Back"}
    </button>
    {#if entityPage.header.location}
      <button class="entity-pill" type="button" onclick={() => entityPage.header.location && onOpenEntity(entityPage.header.location.defName)}>
        {entityPage.header.location.displayName}
      </button>
    {/if}
  </div>

  <article class={`entity-hero entity-${entityPage.pageKind}`}>
    <div class="entity-sigil">{entityCode(entityPage.header.entity)}</div>
    <div class="entity-hero-copy">
      <p class="page-kicker">{pageKindLabel(entityPage.pageKind)}</p>
      <h3>{entityPage.header.title}</h3>
      <div class="entity-hero-tags">
        {#if entityPage.header.subtitle}
          <span>{entityPage.header.subtitle}</span>
        {/if}
        {#if entityPage.header.status}
          <span>{entityPage.header.status}</span>
        {/if}
        {#if sourceContext}
          <span>{sourceContext}</span>
        {/if}
      </div>
      {#each entityPage.summary as paragraph}
        <p>{paragraph}</p>
      {/each}
      <div class="pill-row">
        {#each entityPage.header.tags as tag}
          <span>{label(tag)}</span>
        {/each}
      </div>
    </div>
  </article>

  {#if entityPage.primaryActions.length > 0}
    <section class="entity-command-strip" aria-label="Best moves">
      <div class="entity-command-heading">
        <p class="page-kicker">Command</p>
        <h3>Best moves here</h3>
      </div>
      <div class="entity-primary-actions">
        {#each entityPage.primaryActions as action}
          <article class:locked={!action.isAvailable} class:planned={action.plannedCount > 0} class={`entity-primary-action action-${actionTone(action)}`}>
            <div class="action-rune">{actionCode(action)}</div>
            <div>
              <strong>{action.title}</strong>
              <span>{action.target.displayName} / {action.cost}</span>
              {#if action.recommendationReason}
                <small>{action.recommendationReason}</small>
              {:else if action.lockedReason}
                <small>{action.lockedReason}</small>
              {:else if action.outcome}
                <small>{action.outcome}</small>
              {/if}
            </div>
            <button type="button" disabled={!action.isAvailable} onclick={() => openActionSheet(action)}>
              {action.plannedCount > 0 ? "Queued" : "Plan"}
            </button>
          </article>
        {/each}
      </div>
    </section>
  {/if}

  {#if entityPage.stats.length > 0 || entityPage.traits.length > 0 || entityPage.relationshipSignals.length > 0}
    <section class="entity-signal-board" aria-label="Signals">
      {#each entityPage.stats as signal}
        <article class="entity-signal stat-signal" style={`${tokenStyle(signal.token)} ${signalFill(signal.value, signal.max)}`}>
          <span class="signal-icon">{signal.token.icon}</span>
          <div>
            <strong>{signal.label}</strong>
            <small>{signal.token.tone}</small>
          </div>
          <b>{signal.value}{signal.max ? ` / ${signal.max}` : ""}</b>
          <i aria-hidden="true"></i>
        </article>
      {/each}
      {#each entityPage.relationshipSignals as signal}
        <article class="entity-signal relationship-signal" style={`${tokenStyle(signal.token)} ${signalFill(signal.value, 100)}`}>
          <span class="signal-icon">{signal.token.icon}</span>
          <div>
            <strong>{signal.label}</strong>
            <small>{signal.direction}</small>
          </div>
          <b>{signal.value}</b>
          <i aria-hidden="true"></i>
        </article>
      {/each}
      {#each entityPage.traits as signal}
        <article class="entity-signal trait-signal" style={tokenStyle(signal.token)}>
          <span class="signal-icon">{signal.token.icon}</span>
          <div>
            <strong>{signal.label}</strong>
            {#if signal.summary}<small>{signal.summary}</small>{:else}<small>{signal.tone}</small>{/if}
          </div>
        </article>
      {/each}
    </section>
  {/if}

  {#if entityPage.goals.length > 0}
    <section class="goal-strip entity-goals" aria-label="Entity goals">
      {#each entityPage.goals as goal}
        {@const action = primaryGoalAction(goal)}
        {@const deadline = goalDeadlineLabel(goal)}
        {@const consequence = goalConsequenceText(goal)}
        <article class={`goal-card goal-${goalTone(goal)}`}>
          <div>
            <div class="goal-meta-row">
              <span>{goal.presentation?.categoryLabel ?? label(goal.kind)}</span>
              {#if deadline}
                <span class={`goal-deadline-chip deadline-${goal.deadline?.state ?? "open"}`}>{deadline}</span>
              {/if}
            </div>
            <strong>{goal.title}</strong>
            <p>{goal.summary}</p>
            {#if consequence}
              <p class="goal-consequence">{consequence}</p>
            {/if}
            {#if action?.recommendationReason}
              <small class="recommendation-reason">{action.recommendationReason}</small>
            {/if}
            {#if action && !action.isAvailable && action.lockedReason}
              <small class="goal-lock-note">{action.lockedReason}</small>
            {/if}
          </div>
          {#if action}
            <button type="button" disabled={!action.isAvailable} onclick={() => openActionSheet(action)}>
              {action.title}
            </button>
          {/if}
        </article>
      {/each}
    </section>
  {/if}

  {#if entityPage.person}
    <section class="panel entity-section person-dossier-grid">
      <div class="entity-section-heading">
        <p class="page-kicker">Relationship</p>
        <h3>Character dossier</h3>
      </div>
      {#if entityPage.person.currentSituation}
        <article class="situation-card">
          <span>Now</span>
          <p>{entityPage.person.currentSituation}</p>
        </article>
      {/if}
      {#if entityPage.person.relationship}
        <article class="relationship-card">
          <span>{entityPage.person.relationship.label}</span>
          <div class="relationship-meter dossier-meter-stack">
            <div class="stat-meter" style={meterStyle(statPercent(entityPage.person.relationship.trust))}>
              <span>Trust</span><i></i><b>{entityPage.person.relationship.trust ?? "?"}</b>
            </div>
            <div class="stat-meter" style={meterStyle(statPercent(entityPage.person.relationship.familiarity))}>
              <span>Familiarity</span><i></i><b>{entityPage.person.relationship.familiarity ?? "?"}</b>
            </div>
            <div class="stat-meter" style={meterStyle(statPercent(entityPage.person.relationship.respect))}>
              <span>Respect</span><i></i><b>{entityPage.person.relationship.respect ?? "?"}</b>
            </div>
          </div>
        </article>
      {:else}
        <article class="relationship-card self-card">
          <span>Self</span>
          <p class="empty-note">This is you.</p>
        </article>
      {/if}
      {#if entityPage.person.knownFacts.length > 0}
        <div class="fact-grid dossier-facts">
          {#each entityPage.person.knownFacts as fact}
            <span><strong>{fact.label}</strong>{fact.value}</span>
          {/each}
        </div>
      {/if}
      {#if entityPage.person.memories.length > 0}
        <div class="memory-list memory-timeline">
          {#each entityPage.person.memories as memory, index}
            <p><span>{index + 1}</span>{memory}</p>
          {/each}
        </div>
      {/if}
    </section>
  {/if}

  {#if entityPage.place}
    <section class="panel entity-section place-board-grid">
      <div class="entity-section-heading">
        <p class="page-kicker">Location</p>
        <h3>Who is here, what is happening, where you can go</h3>
      </div>
      <article class="place-cast-card">
        <span>People Here</span>
        <div class="pill-row">
          {#each entityPage.place.peopleHere as person}
            <button class="entity-pill" type="button" onclick={() => onOpenEntity(person.defName)}>
              {person.displayName}
            </button>
          {:else}
            <p class="empty-note">No one you know is here right now.</p>
          {/each}
        </div>
      </article>
      {#if entityPage.place.localHooks.length > 0}
        <article class="local-hook-card">
          <span>Local Hooks</span>
          {#each entityPage.place.localHooks as hook}
            <p>{hook}</p>
          {/each}
        </article>
      {/if}
      {#if entityPage.place.connectedPlaces.length > 0}
        <div class="panel-subsection exits-card">
          <p class="page-kicker">Connected Places</p>
          <div class="pill-row">
            {#each entityPage.place.connectedPlaces as place}
              <button class="entity-pill" type="button" onclick={() => onOpenEntity(place.defName)}>
                {place.displayName}
              </button>
            {/each}
          </div>
        </div>
      {/if}
      {#if entityPage.place.activities.length > 0}
        <div class="choice-grid compact-actions location-actions">
          {#each entityPage.place.activities as action}
            <article class={`choice-card action-${actionTone(action)}`}>
              <div class="action-rune">{actionCode(action)}</div>
              <div class="choice-content">
                <strong>{action.title}</strong>
                <span>{action.cost}</span>
              </div>
              <button type="button" onclick={() => openActionSheet(action)}>Plan</button>
            </article>
          {/each}
        </div>
      {/if}
    </section>
  {/if}

  {#if entityPage.rumor}
    <section class="panel entity-section rumor-file-grid">
      <div class="entity-section-heading">
        <p class="page-kicker">Investigation</p>
        <h3>Rumor pressure</h3>
      </div>
      <div class="rumor-tension-grid">
        <article class="rumor-gauge heat" style={meterStyle(statPercent(entityPage.rumor.heat))}>
          <span>Heat</span>
          <strong>{entityPage.rumor.heat ?? "?"}</strong>
          <i></i>
        </article>
        <article class="rumor-gauge" style={meterStyle(statPercent(entityPage.rumor.credibility))}>
          <span>Credibility</span>
          <strong>{entityPage.rumor.credibility ?? "?"}</strong>
          <i></i>
        </article>
      </div>
      <div class="rumor-links">
        {#if entityPage.rumor.subject}
          <button class="entity-pill suspect-pill" type="button" onclick={() => entityPage.rumor?.subject && onOpenEntity(entityPage.rumor.subject.defName)}>
            Subject: {entityPage.rumor.subject.displayName}
          </button>
        {/if}
        {#if entityPage.rumor.location}
          <button class="entity-pill source-pill" type="button" onclick={() => entityPage.rumor?.location && onOpenEntity(entityPage.rumor.location.defName)}>
            Place: {entityPage.rumor.location.displayName}
          </button>
        {/if}
      </div>
      {#if entityPage.rumor.recentSpread.length > 0}
        <div class="memory-list rumor-spread-timeline">
          {#each entityPage.rumor.recentSpread as spread, index}
            <p><span>{index + 1}</span>{spread}</p>
          {/each}
        </div>
      {/if}
    </section>
  {/if}

  {#if entityPage.subject}
    <section class="panel entity-section">
      <h3>Progress</h3>
      <div class="fact-grid">
        {#each entityPage.subject.progress as fact}
          <span><strong>{fact.label}</strong>{fact.value}</span>
        {/each}
      </div>
      {#if entityPage.subject.studyActions.length > 0}
        <div class="choice-grid compact-actions">
          {#each entityPage.subject.studyActions as action}
            <article class={`choice-card action-${actionTone(action)}`}>
              <div class="action-rune">{actionCode(action)}</div>
              <div class="choice-content">
                <strong>{action.title}</strong>
                <span>{action.cost}</span>
              </div>
              <button type="button" onclick={() => openActionSheet(action)}>Plan</button>
            </article>
          {/each}
        </div>
      {/if}
    </section>
  {/if}

  {#if entityPage.group}
    <section class="panel entity-section group-dossier-grid">
      <div class="entity-section-heading">
        <p class="page-kicker">Group</p>
        <h3>Circle dossier</h3>
      </div>
      <article class="group-focus-card">
        <span>{entityPage.group.role ?? "Known Circle"}</span>
        <p>{entityPage.group.currentFocus ?? "This group is part of your known world."}</p>
      </article>
      <article class="group-members-card">
        <span>Known Members</span>
        <div class="pill-row">
          {#each entityPage.group.members as member}
            <button class="entity-pill" type="button" onclick={() => onOpenEntity(member.defName)}>
              {member.displayName}
            </button>
          {:else}
            <p class="empty-note">No individual members are known yet.</p>
          {/each}
        </div>
      </article>
    </section>
  {/if}

  {#if entityPage.generic}
    <section class="panel entity-section generic-dossier-grid">
      <div class="entity-section-heading">
        <p class="page-kicker">File</p>
        <h3>Known details</h3>
      </div>
      {#if entityPage.generic.facts.length > 0}
        <div class="fact-grid dossier-facts">
          {#each entityPage.generic.facts as fact}
            <span><strong>{fact.label}</strong>{fact.value}</span>
          {/each}
        </div>
      {:else}
        <p class="empty-note">No details are known yet.</p>
      {/if}
    </section>
  {/if}

  <section class="panel entity-section entity-actions-panel">
    <div class="panel-header">
      <div>
        <p class="page-kicker">Moves</p>
        <h3>Action routes</h3>
      </div>
      <span>{entityPage.actions.filter((action) => action.isAvailable).length} ready</span>
    </div>
    <div class="entity-action-group-list">
      {#each entityPage.actionGroups as group}
        <section class={`entity-action-group group-${group.tone}`}>
          <div class="entity-action-group-header">
            <div>
              <strong>{group.title}</strong>
              <p>{group.summary}</p>
            </div>
            <span>{group.actions.filter((action) => action.isAvailable).length} ready</span>
          </div>
          <div class="choice-grid">
            {#each group.actions as action}
              <article class:locked={!action.isAvailable} class:planned={action.plannedCount > 0} class={`choice-card action-${actionTone(action)}`}>
                <div class="action-rune">{actionCode(action)}</div>
                <div class="choice-content">
                  <div class="choice-title-row">
                    <strong>{action.title}</strong>
                    <span>{action.cost}</span>
                  </div>
                  {#if action.description}<p class="action-outcome">{action.description}</p>{/if}
                  {#if action.lockedReason}<em>{action.lockedReason}</em>{/if}
                </div>
                <button type="button" disabled={!action.isAvailable} onclick={() => openActionSheet(action)}>
                  {action.plannedCount > 0 ? "Queued" : "Plan"}
                </button>
              </article>
            {/each}
          </div>
        </section>
      {:else}
        <div class="choice-grid">
          {#each entityPage.actions as action}
            <article class:locked={!action.isAvailable} class:planned={action.plannedCount > 0} class={`choice-card action-${actionTone(action)}`}>
              <div class="action-rune">{actionCode(action)}</div>
              <div class="choice-content">
                <div class="choice-title-row">
                  <strong>{action.title}</strong>
                  <span>{action.cost}</span>
                </div>
                {#if action.lockedReason}<em>{action.lockedReason}</em>{/if}
              </div>
              <button type="button" disabled={!action.isAvailable} onclick={() => openActionSheet(action)}>Plan</button>
            </article>
          {/each}
        </div>
      {/each}
    </div>
  </section>

  {#if entityPage.related.length > 0}
    <section class="panel entity-section">
      <h3>Connected</h3>
      <div class="pill-row">
        {#each entityPage.related as related}
          <button class="entity-pill" type="button" onclick={() => onOpenEntity(related.defName)}>
            {related.displayName}
          </button>
        {/each}
      </div>
    </section>
  {/if}

  {#if debugMode && entityPage.debugAvailable}
    <section class="panel entity-section debug-inspector">
      <div class="panel-header">
        <h3>Debug Inspector</h3>
        <button class="secondary-action" type="button" onclick={onToggleDebugPanel}>
          {debugPanelOpen ? "Hide Raw Data" : "Show Raw Data"}
        </button>
      </div>
      {#if debugPanelOpen}
        {#if debugLoading}
          <p class="empty-note">Loading inspector...</p>
        {:else if debugPanel}
          <div class="debug-grid">
            <span><strong>Def</strong>{debugPanel.entity.defName}</span>
            <span><strong>Kind</strong>{debugPanel.entity.kind}</span>
          </div>
          <details>
            <summary>Components</summary>
            <pre>{JSON.stringify(debugPanel.entity.components, null, 2)}</pre>
          </details>
          <details>
            <summary>Relationships</summary>
            <pre>{JSON.stringify(debugPanel.entity.relationships, null, 2)}</pre>
          </details>
        {/if}
      {/if}
    </section>
  {/if}

  <ActionPlanSheet
    action={selectedAction}
    {actionCode}
    {actionTone}
    onClose={closeActionSheet}
    onConfirm={onAddAction}
    {onOpenPlan}
  />
</section>

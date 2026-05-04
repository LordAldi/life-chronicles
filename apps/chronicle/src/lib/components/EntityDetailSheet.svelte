<script lang="ts">
  import ActionMenuPreview from "./ActionMenuPreview.svelte";
  import EntityLink from "./EntityLink.svelte";
  import type {
    ActionMenuEntryInspectionView,
    ComponentInspectionView,
    EntityPanelView,
    JsonValue,
    RelationshipInspectionView
  } from "../api";

  export let panel: EntityPanelView | null = null;
  export let loading = false;
  export let error: string | null = null;
  export let plannedCounts: Record<string, number> = {};
  export let showHeading = true;
  export let onOpenEntity: (defName: string) => void = () => {};
  export let onPlanAction: (entry: ActionMenuEntryInspectionView, targetDefName: string) => void =
    () => {};

  const hiddenRelationshipFields = new Set(["sourceID", "targetID"]);

  function label(value: string): string {
    return value
      .replace(/([a-z])([A-Z])/g, "$1 $2")
      .replace(/[_-]+/g, " ")
      .replace(/\b\w/g, (letter) => letter.toUpperCase());
  }

  function componentEntries(component: ComponentInspectionView): Array<[string, JsonValue]> {
    if (component.data && typeof component.data === "object" && !Array.isArray(component.data)) {
      return Object.entries(component.data);
    }
    return [["value", component.data]];
  }

  function valueText(value: JsonValue): string {
    if (Array.isArray(value)) {
      return value.map(valueText).join(", ");
    }
    if (value && typeof value === "object") {
      return JSON.stringify(value);
    }
    if (value === null || value === undefined) {
      return "None";
    }
    return String(value);
  }

  function relationshipFields(relationship: RelationshipInspectionView): Array<[string, JsonValue]> {
    return Object.entries(relationship.fields).filter(([field]) => !hiddenRelationshipFields.has(field));
  }

  function addAction(entry: ActionMenuEntryInspectionView) {
    if (entity) {
      onPlanAction(entry, entity.defName);
    }
  }

  $: entity = panel?.entity ?? null;
  $: components = entity?.components.filter((component) => component.componentName !== "Tags") ?? [];
</script>

<section class="detail-sheet">
  {#if loading}
    <p class="empty-note">Opening the page...</p>
  {:else if error}
    <p class="empty-note error-text">{error}</p>
  {:else if !entity}
    <p class="empty-note">Select an entry to open its page.</p>
  {:else}
    {#if showHeading}
      <div class="detail-heading">
        <p class="page-kicker">{entity.kind}</p>
        <h2>{entity.displayName}</h2>
        <span>{entity.defName}</span>
      </div>
    {/if}

    <div class="tag-row">
      {#each entity.tags as tag}
        <span>{label(tag)}</span>
      {/each}
    </div>

    <div class="mini-grid">
      <section class="mini-panel">
        <h3>Location</h3>
        {#if entity.parentLocation}
          <EntityLink entity={entity.parentLocation} onOpen={onOpenEntity} />
        {:else}
          <p>Not placed</p>
        {/if}
      </section>
      <section class="mini-panel">
        <h3>Children</h3>
        <p>{entity.children.length} visible</p>
      </section>
      <section class="mini-panel">
        <h3>Relationships</h3>
        <p>{entity.relationships.length} records</p>
      </section>
    </div>

    {#if entity.children.length > 0}
      <section class="readout-section">
        <h3>Here</h3>
        <div class="pill-row">
          {#each entity.children as child}
            <EntityLink entity={child} onOpen={onOpenEntity} />
          {/each}
        </div>
      </section>
    {/if}

    <details class="readout-section" open>
      <summary>Records</summary>
      <div class="component-grid">
        {#each components as component}
          <article class="component-card">
            <h4>{label(component.componentName)}</h4>
            <dl>
              {#each componentEntries(component).slice(0, 8) as [field, value]}
                <div>
                  <dt>{label(field)}</dt>
                  <dd>{valueText(value)}</dd>
                </div>
              {/each}
            </dl>
          </article>
        {/each}
      </div>
    </details>

    {#if entity.relationships.length > 0}
      <details class="readout-section" open>
        <summary>Relationships</summary>
        <div class="relationship-list">
          {#each entity.relationships.slice(0, 8) as relationship}
            <article class="relationship-note">
              <strong>
                <EntityLink entity={relationship.source} onOpen={onOpenEntity} />
                <span class="relationship-arrow">to</span>
                <EntityLink entity={relationship.target} onOpen={onOpenEntity} />
              </strong>
              <span>{label(relationship.direction)}</span>
              <dl>
                {#each relationshipFields(relationship).slice(0, 6) as [field, value]}
                  <div>
                    <dt>{label(field)}</dt>
                    <dd>{valueText(value)}</dd>
                  </div>
                {/each}
              </dl>
            </article>
          {/each}
        </div>
      </details>
    {/if}

    <ActionMenuPreview
      actionMenu={entity.actionMenu}
      {plannedCounts}
      onAdd={(entry) => addAction(entry)}
    />
  {/if}
</section>

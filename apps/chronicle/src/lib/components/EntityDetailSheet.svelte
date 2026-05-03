<script lang="ts">
  import ActionMenuPreview from "./ActionMenuPreview.svelte";
  import type {
    ComponentInspectionView,
    EntityPanelView,
    JsonValue,
    RelationshipInspectionView
  } from "../api";

  export let panel: EntityPanelView | null = null;
  export let loading = false;
  export let error: string | null = null;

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

  function relationshipTitle(relationship: RelationshipInspectionView): string {
    if (relationship.direction === "outgoing") {
      return `${relationship.source.displayName} -> ${relationship.target.displayName}`;
    }
    return `${relationship.source.displayName} -> ${relationship.target.displayName}`;
  }

  function relationshipFields(relationship: RelationshipInspectionView): Array<[string, JsonValue]> {
    return Object.entries(relationship.fields).filter(([field]) => !hiddenRelationshipFields.has(field));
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
    <div class="detail-heading">
      <p class="page-kicker">{entity.kind}</p>
      <h2>{entity.displayName}</h2>
      <span>{entity.defName}</span>
    </div>

    <div class="tag-row">
      {#each entity.tags as tag}
        <span>{label(tag)}</span>
      {/each}
    </div>

    <div class="mini-grid">
      <section class="mini-panel">
        <h3>Location</h3>
        <p>{entity.parentLocation?.displayName ?? "Not placed"}</p>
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
            <span>{child.displayName}</span>
          {/each}
        </div>
      </section>
    {/if}

    <section class="readout-section">
      <h3>Records</h3>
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
    </section>

    {#if entity.relationships.length > 0}
      <section class="readout-section">
        <h3>Relationships</h3>
        <div class="relationship-list">
          {#each entity.relationships.slice(0, 8) as relationship}
            <article class="relationship-note">
              <strong>{relationshipTitle(relationship)}</strong>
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
      </section>
    {/if}

    <ActionMenuPreview actionMenu={entity.actionMenu} />
  {/if}
</section>

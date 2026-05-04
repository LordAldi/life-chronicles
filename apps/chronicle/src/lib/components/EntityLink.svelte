<script lang="ts">
  import type { EntityReferenceView } from "../api";

  export let entity: EntityReferenceView;
  export let variant: "default" | "inline" | "subtle" = "default";
  export let onOpen: (defName: string) => void = () => {};
</script>

<button
  class:inline={variant === "inline"}
  class:subtle={variant === "subtle"}
  class="entity-link"
  type="button"
  onclick={() => onOpen(entity.defName)}
>
  {entity.displayName}
</button>

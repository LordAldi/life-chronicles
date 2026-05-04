<script lang="ts">
  import OptionsPage from "../pages/OptionsPage.svelte";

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

<OptionsPage
  {savePath}
  {loadPath}
  {saveMessage}
  {debugMode}
  {onSave}
  {onLoad}
  {onSetSavePath}
  {onSetLoadPath}
  {onSetDebugMode}
  {onReturnToTitle}
/>

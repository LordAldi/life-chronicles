<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    storyFeedView,
    type GoalHookView,
    type StoryFeedView
  } from "../api";
  import PageLoaderCard from "../components/PageLoaderCard.svelte";
  import StoryPage from "../pages/StoryPage.svelte";

  export let actorDefName = "";
  export let loadingBeats: readonly string[] = [];
  export let lastOutcome: {
    title: string;
    body: string[];
    changes: Array<{ label: string; value: string; tone: string }>;
    dateLabel?: string;
    weekLabel?: string;
  } | null = null;
  export let goalTone: (goal: GoalHookView) => string = () => "life";
  export let label: (value: string) => string = (value) => value;
  export let onLoadingChange: (loading: boolean) => void = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};

  let storyFeed: StoryFeedView | null = null;
  let loading = false;
  let error: string | null = null;
  let loadedActor = "";
  let loadSequence = 0;

  function errorMessage(value: unknown): string {
    const apiError = value as { code?: string; message?: string };
    return apiError?.message
      ? `${apiError.code ?? "error"}: ${apiError.message}`
      : value instanceof Error
        ? value.message
        : String(value);
  }

  async function loadStory(actor: string) {
    const sequence = ++loadSequence;
    loading = true;
    error = null;
    onLoadingChange(true);
    try {
      const view = await storyFeedView({ actorDefName: actor, limit: 20 });
      if (sequence === loadSequence) storyFeed = view;
    } catch (caught) {
      if (sequence === loadSequence) error = errorMessage(caught);
    } finally {
      if (sequence === loadSequence) {
        loading = false;
        onLoadingChange(false);
      }
    }
  }

  $: if (actorDefName && actorDefName !== loadedActor) {
    loadedActor = actorDefName;
    void loadStory(actorDefName);
  }

  onDestroy(() => onLoadingChange(false));
</script>

{#if loading}
  <PageLoaderCard
    copy={{
      eyebrow: "Story",
      title: "Opening the chronicle",
      detail: "Collecting recent outcomes, hooks, and linked entities."
    }}
    beats={loadingBeats}
    className="panel-loader"
  />
{:else if error}
  <div class="message error">{error}</div>
{:else}
  <StoryPage {storyFeed} {lastOutcome} {goalTone} {label} {onOpenEntity} />
{/if}

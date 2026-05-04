<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import type { EntityReferenceView, GameSummaryView } from "./api";
  import ActionFeedbackToast from "./components/ActionFeedbackToast.svelte";
  import GameSectionNav from "./components/GameSectionNav.svelte";
  import GameTopbar from "./components/GameTopbar.svelte";
  import PlannedQueueStrip from "./components/PlannedQueueStrip.svelte";
  import ScreenHeading from "./components/ScreenHeading.svelte";
  import GameRouteOutlet from "./GameRouteOutlet.svelte";
  import { createGameSession } from "./gameSession";
  import {
    loadingBeats,
    navItems,
    navMeta
  } from "./gameUi";
  import LoadingBlocker from "./pages/LoadingBlocker.svelte";
  import {
    navigateToRoute,
    routeActiveNavScreen,
    routeFromHash,
    routeHeadingTitle,
    routeScreenLabel,
    routesEqual,
    type GameRoute
  } from "./routes";

  export let initialSummary: GameSummaryView;
  export let initialActiveActor: EntityReferenceView;
  export let initialShowFirstLoop = true;
  export let onReturnToTitle: () => void = () => {};

  const session = createGameSession({
    initialSummary,
    initialActiveActor,
    initialShowFirstLoop
  });
  const sessionState = session.state;

  let route: GameRoute = { name: "today" };
  let previousRoute: GameRoute = { name: "today" };
  let routeLoading = false;
  let entityTitle: string | null = null;
  let pageElement: HTMLElement | null = null;

  function syncRouteFromHash() {
    const next = routeFromHash(window.location.hash);
    if (routesEqual(next, route)) return;
    const resetScroll = shouldResetRouteScroll(route, next);
    previousRoute = route;
    route = next;
    entityTitle = null;
    routeLoading = false;
    session.clearMessage();
    if (resetScroll) scrollRouteToTop();
  }

  function shouldResetRouteScroll(current: GameRoute, next: GameRoute): boolean {
    if (current.name !== next.name) return true;
    if (current.name === "entity" && next.name === "entity") {
      return current.entityDefName !== next.entityDefName;
    }
    return false;
  }

  async function scrollRouteToTop() {
    await tick();
    pageElement?.scrollTo({ top: 0, left: 0 });
    window.scrollTo({ top: 0, left: 0 });
  }

  function openActivity() {
    navigateToRoute({ name: "activity" });
  }

  function openPlan() {
    navigateToRoute({ name: "plan" });
  }

  function openEntity(defName: string) {
    navigateToRoute({ name: "entity", entityDefName: defName, from: route });
  }

  function updateDirectoryRoute(next: GameRoute) {
    navigateToRoute(next, true);
  }

  function backFromEntity() {
    if (route.name === "entity" && route.from) {
      navigateToRoute(route.from);
      return;
    }
    const fallback =
      previousRoute.name === "entity" || previousRoute.name === "activity"
        ? { name: "today" }
        : previousRoute;
    navigateToRoute(fallback);
  }

  function returnToTitle() {
    navigateToRoute({ name: "today" }, true);
    onReturnToTitle();
  }

  function loadingCopy() {
    if ($sessionState.resolving) {
      return {
        eyebrow: "Week In Motion",
        title: "Resolving the fallout",
        detail: "Your choices are becoming scenes, rumors, reactions, and small shifts in the world."
      };
    }
    if (routeLoading) {
      return {
        eyebrow: "Opening Route",
        title: `Opening ${screenLabel}`,
        detail: "Loading the read model owned by this game screen."
      };
    }
    return {
      eyebrow: "Chronicle",
      title: "Syncing the save",
      detail: "Updating the runtime world and returning to the current route."
    };
  }

  onMount(() => {
    if (!window.location.hash) {
      navigateToRoute({ name: "today" }, true);
    } else {
      route = routeFromHash(window.location.hash);
    }
    scrollRouteToTop();
    window.addEventListener("hashchange", syncRouteFromHash);
  });

  onDestroy(() => {
    window.removeEventListener("hashchange", syncRouteFromHash);
  });

  $: activeNavScreen = routeActiveNavScreen(route, $sessionState.activeActor.defName);
  $: screenLabel = routeScreenLabel(route, entityTitle);
  $: headingTitle = routeHeadingTitle(route, entityTitle);
  $: isLoadingBlocked = routeLoading || $sessionState.shellLoading || $sessionState.resolving;
</script>

<main class="app-shell game-shell" inert={isLoadingBlocked}>
  <GameTopbar
    activeActor={$sessionState.activeActor}
    summary={$sessionState.summary}
    onReload={session.reloadGame}
  />

  <div class="game-frame">
    <GameSectionNav
      {navItems}
      {navMeta}
      {activeNavScreen}
      activeActorDefName={$sessionState.activeActor.defName}
    />

    <section
      bind:this={pageElement}
      class="page game-page"
      aria-busy={routeLoading || $sessionState.resolving}
    >
      {#if $sessionState.error}
        <div class="message error">{$sessionState.error}</div>
      {/if}

      <ScreenHeading {screenLabel} title={headingTitle} />

      <ActionFeedbackToast feedback={$sessionState.actionFeedback} />

      <PlannedQueueStrip
        plannedMoments={$sessionState.plannedMoments}
        onOpenPlan={openPlan}
        onRemove={session.removePick}
      />

      <GameRouteOutlet
        {route}
        {session}
        sessionState={$sessionState}
        onRouteLoading={(value) => (routeLoading = value)}
        onEntityTitle={(title) => (entityTitle = title)}
        onOpenActivity={openActivity}
        onOpenPlan={openPlan}
        onOpenEntity={openEntity}
        onDirectoryStateChange={updateDirectoryRoute}
        onBackFromEntity={backFromEntity}
        onReturnToTitle={returnToTitle}
      />
    </section>
  </div>
</main>

<LoadingBlocker
  show={isLoadingBlocked}
  copy={loadingCopy()}
  beats={loadingBeats}
/>

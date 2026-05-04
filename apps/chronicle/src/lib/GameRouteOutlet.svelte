<script lang="ts">
  import type { GameSession, GameSessionState } from "./gameSession";
  import {
    actionCode,
    actionLinkedToGoal,
    actionTone,
    entityCode,
    firstLoop,
    goalTone,
    label,
    loadingBeats,
    meterStyle,
    momentSlots,
    resourcePercent,
    statPercent
  } from "./gameUi";
  import { routeContextLabel, type GameRoute } from "./routes";
  import ActivityRoute from "./routes/ActivityRoute.svelte";
  import DirectoryRoute from "./routes/DirectoryRoute.svelte";
  import EntityRoute from "./routes/EntityRoute.svelte";
  import OptionsRoute from "./routes/OptionsRoute.svelte";
  import PlanRoute from "./routes/PlanRoute.svelte";
  import StoryRoute from "./routes/StoryRoute.svelte";
  import TodayRoute from "./routes/TodayRoute.svelte";

  export let route: GameRoute;
  export let session: GameSession;
  export let sessionState: GameSessionState;
  export let onRouteLoading: (loading: boolean) => void = () => {};
  export let onEntityTitle: (title: string | null) => void = () => {};
  export let onOpenActivity: () => void | Promise<void> = () => {};
  export let onOpenPlan: () => void | Promise<void> = () => {};
  export let onOpenEntity: (defName: string) => void | Promise<void> = () => {};
  export let onDirectoryStateChange: (route: GameRoute) => void = () => {};
  export let onBackFromEntity: () => void | Promise<void> = () => {};
  export let onReturnToTitle: () => void = () => {};
</script>

{#if route.name === "today"}
  <TodayRoute
    actorDefName={session.actorDefName()}
    showFirstLoop={sessionState.showFirstLoop}
    {firstLoop}
    {loadingBeats}
    {label}
    {entityCode}
    {actionCode}
    {actionTone}
    {goalTone}
    {resourcePercent}
    {meterStyle}
    onLoadingChange={onRouteLoading}
    onOpenEntity={onOpenEntity}
    onAddAction={session.addAction}
    onOpenActivity={onOpenActivity}
    onDismissFirstLoop={session.dismissFirstLoop}
  />
{:else if route.name === "activity"}
  <ActivityRoute
    actorDefName={session.actorDefName()}
    draftPicks={sessionState.draftPicks}
    {loadingBeats}
    {momentSlots}
    {label}
    {goalTone}
    {actionCode}
    {actionTone}
    {actionLinkedToGoal}
    onLoadingChange={onRouteLoading}
    onOpenEntity={onOpenEntity}
    onAddAction={session.addAction}
  />
{:else if route.name === "people"}
  <DirectoryRoute
    mode="people"
    actorDefName={session.actorDefName()}
    query={route.query}
    filter={route.filter}
    {loadingBeats}
    onLoadingChange={onRouteLoading}
    onOpenEntity={onOpenEntity}
    onDirectoryStateChange={(query, filter) =>
      onDirectoryStateChange({ name: "people", query, filter })}
  />
{:else if route.name === "map"}
  <DirectoryRoute
    mode="map"
    actorDefName={session.actorDefName()}
    query={route.query}
    filter={route.filter}
    {loadingBeats}
    onLoadingChange={onRouteLoading}
    onOpenEntity={onOpenEntity}
    onDirectoryStateChange={(query, filter) =>
      onDirectoryStateChange({ name: "map", query, filter })}
  />
{:else if route.name === "plan"}
  <PlanRoute
    actorDefName={session.actorDefName()}
    draftPicks={sessionState.draftPicks}
    resolving={sessionState.resolving}
    {loadingBeats}
    onLoadingChange={onRouteLoading}
    onOpenActivity={onOpenActivity}
    onOpenEntity={onOpenEntity}
    onMovePick={session.movePick}
    onRemovePick={session.removePick}
    onResolveDraft={session.resolveDraft}
  />
{:else if route.name === "story"}
  <StoryRoute
    actorDefName={session.actorDefName()}
    {loadingBeats}
    lastOutcome={sessionState.lastOutcome}
    {goalTone}
    {label}
    onLoadingChange={onRouteLoading}
    onOpenEntity={onOpenEntity}
  />
{:else if route.name === "options"}
  <OptionsRoute
    savePath={sessionState.savePath}
    loadPath={sessionState.loadPath}
    saveMessage={sessionState.saveMessage}
    debugMode={sessionState.debugMode}
    onSave={session.saveCurrentGame}
    onLoad={session.loadExistingSave}
    onSetSavePath={session.setSavePath}
    onSetLoadPath={session.setLoadPath}
    onSetDebugMode={session.setDebugMode}
    onReturnToTitle={onReturnToTitle}
  />
{:else if route.name === "entity"}
  <EntityRoute
    actorDefName={session.actorDefName()}
    entityDefName={route.entityDefName}
    debugMode={sessionState.debugMode}
    sourceContext={routeContextLabel(route.from)}
    {loadingBeats}
    {label}
    {entityCode}
    {actionCode}
    {actionTone}
    {goalTone}
    {statPercent}
    {meterStyle}
    onLoadingChange={onRouteLoading}
    onTitleChange={onEntityTitle}
    onBack={onBackFromEntity}
    onOpenEntity={onOpenEntity}
    onAddAction={session.addAction}
    onOpenPlan={onOpenPlan}
  />
{/if}

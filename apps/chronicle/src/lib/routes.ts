import type { NavScreen } from "./gameUi";

export type GameRoute =
  | { name: "today" }
  | { name: "activity" }
  | { name: "people"; query: string; filter: string }
  | { name: "map"; query: string; filter: string }
  | { name: "plan" }
  | { name: "story" }
  | { name: "options" }
  | { name: "entity"; entityDefName: string; from?: GameRoute };

export type GameRouteName = GameRoute["name"];

const routeSegments: Record<Exclude<GameRouteName, "entity">, string> = {
  today: "today",
  activity: "activity",
  people: "people",
  map: "map",
  plan: "plan",
  story: "story",
  options: "options"
};

export function routeFromHash(hash = ""): GameRoute {
  const [path, params] = routeParts(hash);
  if (!path) return { name: "today" };
  const [segment, ...rest] = path.split("/");
  if (segment === "entity") {
    const entityDefName = decodeURIComponent(rest.join("/"));
    const from = routeFromRef(params.get("from"));
    return entityDefName ? { name: "entity", entityDefName, from } : { name: "today" };
  }
  if (segment === "activity") return { name: "activity" };
  if (segment === "people") return directoryRoute("people", params);
  if (segment === "map") return directoryRoute("map", params);
  if (segment === "plan") return { name: "plan" };
  if (segment === "story") return { name: "story" };
  if (segment === "options") return { name: "options" };
  return { name: "today" };
}

export function hrefForRoute(route: GameRoute): string {
  if (route.name === "entity") {
    const params = new URLSearchParams();
    if (route.from) {
      params.set("from", routeRef(route.from));
    }
    return hashPath(`entity/${encodeURIComponent(route.entityDefName)}`, params);
  }
  if (route.name === "people" || route.name === "map") {
    const params = new URLSearchParams();
    if (route.filter && route.filter !== "spotlight") params.set("filter", route.filter);
    if (route.query.trim()) params.set("q", route.query.trim());
    return hashPath(routeSegments[route.name], params);
  }
  return `#/${routeSegments[route.name]}`;
}

export function routesEqual(left: GameRoute, right: GameRoute): boolean {
  return hrefForRoute(left) === hrefForRoute(right);
}

export function navigateToRoute(route: GameRoute, replace = false) {
  if (typeof window === "undefined") return;
  const href = hrefForRoute(route);
  const current = `${window.location.hash || ""}`;
  if (replace) {
    window.history.replaceState(null, "", href);
    window.dispatchEvent(new Event("hashchange"));
    return;
  }
  if (current === href) {
    window.dispatchEvent(new Event("hashchange"));
    return;
  }
  window.location.hash = href;
}

export function routeForNavScreen(screen: NavScreen, actorDefName?: string | null): GameRoute {
  if (screen === "Me") {
    return actorDefName ? { name: "entity", entityDefName: actorDefName } : { name: "today" };
  }
  if (screen === "People") return { name: "people", query: "", filter: "spotlight" };
  if (screen === "Map") return { name: "map", query: "", filter: "spotlight" };
  if (screen === "Plan") return { name: "plan" };
  if (screen === "Story") return { name: "story" };
  if (screen === "Options") return { name: "options" };
  return { name: "today" };
}

export function routeActiveNavScreen(
  route: GameRoute,
  actorDefName?: string | null
): NavScreen | null {
  if (route.name === "activity") return "Today";
  if (route.name === "people") return "People";
  if (route.name === "map") return "Map";
  if (route.name === "plan") return "Plan";
  if (route.name === "story") return "Story";
  if (route.name === "options") return "Options";
  if (route.name === "entity" && route.entityDefName === actorDefName) return "Me";
  if (route.name === "today") return "Today";
  return null;
}

export function routeScreenLabel(route: GameRoute, entityTitle?: string | null): string {
  if (route.name === "activity") return "Activity Board";
  if (route.name === "people") return "People";
  if (route.name === "map") return "Map";
  if (route.name === "plan") return "Plan";
  if (route.name === "story") return "Story";
  if (route.name === "options") return "Options";
  if (route.name === "entity") return entityTitle ?? "Entity";
  return "Today";
}

export function routeHeadingTitle(route: GameRoute, entityTitle?: string | null): string {
  if (route.name === "activity") return "Choose how to spend your time";
  if (route.name === "people") return "People";
  if (route.name === "map") return "Map";
  if (route.name === "plan") return "Shape the week";
  if (route.name === "story") return "What changed";
  if (route.name === "options") return "Options";
  if (route.name === "entity") return entityTitle ?? "Opening page";
  return "What happens now?";
}

export function routeContextLabel(route?: GameRoute): string | null {
  if (!route) return null;
  if (route.name === "activity") return "Activity Board";
  if (route.name === "people") return route.query.trim() ? "People Search" : "People";
  if (route.name === "map") return route.query.trim() ? "Map Search" : "Map";
  if (route.name === "plan") return "Plan";
  if (route.name === "story") return "Story";
  if (route.name === "options") return "Options";
  if (route.name === "entity") return "Entity";
  return "Today";
}

function routeParts(hash: string): [string, URLSearchParams] {
  const raw = hash.replace(/^#\/?/, "").trim();
  const [path, query = ""] = raw.split("?");
  return [path, new URLSearchParams(query)];
}

function directoryRoute(name: "people" | "map", params: URLSearchParams): GameRoute {
  return {
    name,
    query: params.get("q") ?? "",
    filter: params.get("filter") ?? "spotlight"
  };
}

function hashPath(path: string, params: URLSearchParams): string {
  const query = params.toString();
  return `#/${path}${query ? `?${query}` : ""}`;
}

function routeRef(route: GameRoute): string {
  return hrefForRoute(withoutEntityFrom(route)).replace(/^#/, "");
}

function routeFromRef(ref: string | null): GameRoute | undefined {
  if (!ref) return undefined;
  const normalized = ref.startsWith("#") ? ref : `#${ref.startsWith("/") ? ref : `/${ref}`}`;
  const route = routeFromHash(normalized);
  return route.name === "entity" ? undefined : route;
}

function withoutEntityFrom(route: GameRoute): GameRoute {
  if (route.name === "entity") {
    return { name: "entity", entityDefName: route.entityDefName };
  }
  return route;
}

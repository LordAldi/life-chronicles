import { chromium } from "@playwright/test";
import { mkdir } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const appRoot = path.resolve(__dirname, "..");
const port = Number(process.env.CHRONICLE_SMOKE_PORT ?? 4175);
const baseUrl = `http://127.0.0.1:${port}`;
const screenshotDir = path.join(appRoot, "smoke-artifacts", "screenshots");

async function capture(page, viewportName, name, selector = ".game-page") {
  await page.locator(selector).waitFor({ state: "visible" });
  await page.screenshot({
    path: path.join(screenshotDir, `${viewportName}-${name}.png`),
    fullPage: true
  });
}

async function openNav(page, name) {
  await page.getByLabel("Life Chronicle sections").getByRole("link", { name, exact: true }).click();
  await page.locator(".game-page").waitFor({ state: "visible" });
}

async function assertNoRawDebugText(page, label) {
  const text = await page.locator(".game-page").innerText();
  const blocked = ["StudentState", "Relationship_", "Parent ID", "parentID", "Actor_", "Zone_", "Rumor_"];
  for (const snippet of blocked) {
    if (text.includes(snippet)) {
      throw new Error(`${label} leaked raw debug text: ${snippet}`);
    }
  }
}

async function assertHashQuery(page, routeName, key, value) {
  await page.waitForFunction(
    ({ routeName, key, value }) => {
      const hash = window.location.hash;
      if (!hash.startsWith(`#/${routeName}`)) return false;
      const query = hash.includes("?") ? hash.slice(hash.indexOf("?") + 1) : "";
      return new URLSearchParams(query).get(key) === value;
    },
    { routeName, key, value }
  );
}

async function assertEntityFromRoute(page, routeName) {
  await page.waitForFunction((routeName) => {
    const hash = window.location.hash;
    if (!hash.startsWith("#/entity/")) return false;
    const query = hash.includes("?") ? hash.slice(hash.indexOf("?") + 1) : "";
    const from = new URLSearchParams(query).get("from") ?? "";
    return decodeURIComponent(from).startsWith(`/${routeName}`);
  }, routeName);
}

async function captureCoreScreens(page, viewportName) {
  await page.locator(".start-screen").waitFor({ state: "visible" });
  await capture(page, viewportName, "start", ".start-screen");
  await page.getByRole("button", { name: "Start New Chronicle", exact: true }).click();
  await page.getByRole("heading", { name: "What kind of chronicle?", exact: true }).waitFor();
  await page.getByText("Story / Small", { exact: true }).waitFor();
  await page.getByText("Generated / Benchmark", { exact: true }).waitFor();
  await page.getByText("A large benchmark world tuned for paged discovery instead of giant lists.").waitFor();
  await capture(page, viewportName, "start-profile", ".start-screen");
  await page.getByRole("button", { name: "Prepare Profile", exact: true }).click();
  await page.getByRole("heading", { name: "Who will you play?", exact: true }).waitFor();
  await capture(page, viewportName, "start-setup", ".start-screen");
  await page.getByRole("button", { name: "Begin Chronicle", exact: true }).click();
  await page.getByRole("heading", { name: "What happens now?", exact: true }).waitFor();

  await openNav(page, "Today");
  await page.getByText("Mon, Apr 6", { exact: true }).waitFor();
  await capture(page, viewportName, "today");
  await assertNoRawDebugText(page, "today");

  await page.getByRole("button", { name: "Open Activity Board", exact: true }).click();
  await page.getByRole("heading", { name: "Choose how to spend your time", exact: true }).waitFor();
  await capture(page, viewportName, "activity-board");
  await assertNoRawDebugText(page, "activity-board");

  await openNav(page, "People");
  await capture(page, viewportName, "people");
  await assertNoRawDebugText(page, "people");
  await page.getByRole("searchbox", { name: "Search People" }).fill("Kenji");
  await assertHashQuery(page, "people", "q", "Kenji");
  await page.getByRole("button", { name: /Kenji/ }).click();
  await assertEntityFromRoute(page, "people");
  await page.locator(".entity-hero h3", { hasText: "Kenji" }).waitFor();
  await page.getByText("Best moves here", { exact: true }).waitFor();
  await page.locator(".entity-signal-board strong").filter({ hasText: /^Trust$/ }).first().waitFor();
  await page.locator(".entity-primary-action").first().getByRole("button", { name: "Plan", exact: true }).click();
  await page.getByRole("dialog").getByText("Add to Plan", { exact: true }).waitFor();
  await page.getByRole("dialog").getByText("Time", { exact: true }).waitFor();
  await capture(page, viewportName, "person-action-sheet");
  await page.getByRole("dialog").getByRole("button", { name: "Add to Plan", exact: true }).click();
  await page.getByRole("dialog").getByText("Queued for this week.", { exact: true }).waitFor();
  await capture(page, viewportName, "person-action-added");
  await page.getByRole("dialog").getByRole("button", { name: "Keep Browsing", exact: true }).click();
  await page.getByLabel("Queued moments").getByRole("button", { name: "Remove Hang Out", exact: true }).click();
  await page.getByLabel("Queued moments").waitFor({ state: "hidden" });
  await capture(page, viewportName, "person-page");
  await assertNoRawDebugText(page, "person-page");
  await page.getByRole("button", { name: /^Back/ }).click();
  await assertHashQuery(page, "people", "q", "Kenji");
  await page.getByRole("searchbox", { name: "Search People" }).waitFor();
  await page.getByRole("searchbox", { name: "Search People" }).fill("Literature");
  await assertHashQuery(page, "people", "q", "Literature");
  await page.getByRole("button", { name: /Literature Club/ }).click();
  await assertEntityFromRoute(page, "people");
  await page.locator(".entity-hero h3", { hasText: "Literature Club" }).waitFor();
  await capture(page, viewportName, "group-page");
  await assertNoRawDebugText(page, "group-page");

  await openNav(page, "Map");
  await capture(page, viewportName, "places");
  await assertNoRawDebugText(page, "places");
  await page.getByRole("searchbox", { name: "Search Map" }).fill("Courtyard");
  await assertHashQuery(page, "map", "q", "Courtyard");
  await page.getByRole("button", { name: /Courtyard/ }).click();
  await assertEntityFromRoute(page, "map");
  await page.locator(".entity-hero h3", { hasText: "Courtyard" }).waitFor();
  await page
    .locator(".entity-signal-board strong")
    .filter({ hasText: /^Rumor Source$/ })
    .first()
    .waitFor();
  await capture(page, viewportName, "place-page");
  await assertNoRawDebugText(page, "place-page");

  await openNav(page, "Plan");
  await page.getByText("Apr 6 - 12", { exact: true }).waitFor();
  await capture(page, viewportName, "plan-empty");
  await assertNoRawDebugText(page, "plan-empty");

  await openNav(page, "Options");
  await capture(page, viewportName, "options");
  await assertNoRawDebugText(page, "options");
  await page.getByRole("checkbox").check();
  await capture(page, viewportName, "options-debug-on");
}

async function captureResolvedStory(page, viewportName) {
  await openNav(page, "Today");
  await page.getByRole("button", { name: "Open Activity Board", exact: true }).click();
  await page
    .locator(".choice-card")
    .filter({ hasText: "Look For Rumors" })
    .first()
    .getByRole("button", { name: "Plan", exact: true })
    .click();

  await openNav(page, "Plan");
  await page.getByRole("button", { name: "Resolve Week", exact: true }).click();
  await page.getByRole("heading", { name: "What changed", exact: true }).waitFor();
  await page.getByText("Week 2 begins", { exact: true }).waitFor();
  await page.getByText("Monday, Apr 13, 2026").waitFor();
  await capture(page, viewportName, "story");
  await assertNoRawDebugText(page, "story");

  await page.getByRole("button", { name: "Courtyard Argument", exact: true }).first().click();
  await page.locator(".entity-hero h3", { hasText: "Courtyard Argument" }).waitFor();
  await page.locator(".entity-signal-board strong").filter({ hasText: /^Credibility$/ }).first().waitFor();
  await capture(page, viewportName, "rumor-page");
  await assertNoRawDebugText(page, "rumor-page");
}

async function captureGeneratedBenchmark(page, viewportName) {
  await page.goto(baseUrl, { waitUntil: "networkidle" });
  await page.locator(".start-shell").waitFor({ state: "visible" });
  await page.getByRole("button", { name: "Start New Chronicle", exact: true }).click();
  await page.getByRole("heading", { name: "What kind of chronicle?", exact: true }).waitFor();
  await page.getByRole("button", { name: /Northbridge Benchmark 1K/ }).click();
  await page.getByRole("button", { name: "Prepare Profile", exact: true }).click();
  await page.getByRole("heading", { name: "Who will you play?", exact: true }).waitFor();
  await page.getByRole("button", { name: "Begin Chronicle", exact: true }).click();
  await page.getByRole("heading", { name: "What happens now?", exact: true }).waitFor();

  await openNav(page, "People");
  await capture(page, viewportName, "generated-people");
  await assertNoRawDebugText(page, "generated-people");

  await openNav(page, "Map");
  await capture(page, viewportName, "generated-places");
  await assertNoRawDebugText(page, "generated-places");
}

process.env.VITE_CHRONICLE_SMOKE = "1";
const server = await createServer({
  root: appRoot,
  mode: "smoke",
  server: { host: "127.0.0.1", port, strictPort: true },
  logLevel: "warn"
});

try {
  await mkdir(screenshotDir, { recursive: true });
  await server.listen();

  const browser = await chromium.launch();
  const viewports = [
    { name: "desktop", width: 1366, height: 900 },
    { name: "narrow", width: 1024, height: 768 },
    { name: "mobile", width: 390, height: 844 }
  ];

  for (const viewport of viewports) {
    const page = await browser.newPage({ viewport });
    await page.goto(baseUrl, { waitUntil: "networkidle" });
    await page.locator(".start-shell").waitFor({ state: "visible" });
    await captureCoreScreens(page, viewport.name);
    await captureResolvedStory(page, viewport.name);
    await captureGeneratedBenchmark(page, viewport.name);
    await page.close();
  }

  await browser.close();
  console.log(`Captured ${viewports.length * 19} screenshots in ${screenshotDir}`);
} finally {
  await server.close();
}

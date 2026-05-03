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

async function captureSection(page, section, viewportName) {
  await page.getByRole("button", { name: section }).click();
  await page.locator(".chronicle-page").first().waitFor({ state: "visible" });
  await page.screenshot({
    path: path.join(screenshotDir, `${viewportName}-${section.toLowerCase()}.png`),
    fullPage: true
  });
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
    { name: "narrow", width: 1024, height: 768 }
  ];
  const sections = ["Now", "Self", "People", "Places", "Plan", "Story"];

  for (const viewport of viewports) {
    const page = await browser.newPage({ viewport });
    await page.goto(baseUrl, { waitUntil: "networkidle" });
    await page.locator(".app-shell").waitFor({ state: "visible" });
    for (const section of sections) {
      await captureSection(page, section, viewport.name);
    }
    await page.close();
  }

  await browser.close();
  console.log(`Captured ${viewports.length * sections.length} screenshots in ${screenshotDir}`);
} finally {
  await server.close();
}

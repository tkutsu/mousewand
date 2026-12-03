// Every page as it looks, in light and dark, against the shots in e2e/look/.
// After a deliberate change: pnpm test:look --update-snapshots.

import { STATE, expect, test } from "./fixture";

// Each page by its title, and the name of its shot.
const pages = [
  ["General", "general"],
  ["Appearance", "appearance"],
  ["All Apps", "all-apps"],
  ["Current App (Firefox)", "firefox"],
  ["Settings Window", "settings-window"],
  ["Shapes", "shapes"],
];

for (const [name, shot] of pages) {
  test(name, async ({ page }) => {
    await page.getByRole("navigation").getByRole("button", { name }).click();
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(name);
    await expect(page).toHaveScreenshot(`${shot}.png`);
  });
}

test.describe("with setup notes", () => {
  test.use({
    backend: {
      state: STATE,
      notes: ["labwc doesn't say which window is under the cursor. Turn on `followMouse` in its `rc.xml`."],
      saveError: null,
    },
  });

  test("Setup", async ({ page }) => {
    await page.getByRole("navigation").getByRole("button", { name: "Setup" }).click();
    await expect(page).toHaveScreenshot("setup.png");
  });
});

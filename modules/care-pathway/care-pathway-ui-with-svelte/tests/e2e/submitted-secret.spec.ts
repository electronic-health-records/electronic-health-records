// FH-10: a secret that is submitted does not come back, in the HTML or in the data the page is drawn from. No
// authentication service runs here, so each of these is a sign-in that failed.
import { expect, test } from "@playwright/test";

test("the emailed link's page does not repeat its token", async ({ page }) => {
  for (const path of ["/verify", "/verify/__data.json"]) {
    const answer = await page.request.get(`${path}?token=MARKER-token`);
    expect(answer.status(), path).toBe(200);
    expect(await answer.text(), path).not.toContain("MARKER");
  }
  await page.goto("/verify?token=MARKER-token");
  await expect(page.getByRole("alert")).toContainText("could not reach");
  // The Share menu's links are made from the page's address, unless they are told otherwise.
  await expect(page.locator('[data-target-id="email"]')).toHaveAttribute(
    "href",
    /%2Fsignin$/,
  );
  expect(await page.content()).not.toContain("MARKER");
});

test("the sign-in form says that it failed, and does not repeat the address", async ({
  page,
}) => {
  await page.goto("/signin");
  await page.getByLabel("Email").fill("MARKER@example.test");
  await page.getByRole("button", { name: "Send magic link" }).click();
  await expect(page.getByRole("alert")).toContainText("Could not send");
  expect(await page.content()).not.toContain("MARKER");
});

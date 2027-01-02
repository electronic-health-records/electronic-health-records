import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// Against the real service (playwright.config.ts). Every person, payer and price is made up.

async function open(page: Page, path: string) {
  await page.goto(path);
  await expect(page.locator("html")).toHaveAttribute("data-hydrated");
}

async function fillClaim(page: Page) {
  await page.getByLabel("Claim reference").fill("claim-1");
  await page.getByLabel("Patient reference").fill("patient-1");
  await page.getByLabel("Check on").fill("2026-03-10");
  await page.getByLabel("Insurer").fill("insurer-1");
  await page.getByLabel("First day").fill("2026-01-01");
  const line = page.getByRole("group", { name: "Line 1" });
  await line.getByLabel("Date of service").fill("2026-03-02");
  await line.getByLabel("Code system").selectOption("other");
  await line.getByLabel("Code", { exact: true }).fill("visit");
  await line.getByLabel("Amount for the line").fill("125.50");
}

const check = (page: Page) =>
  page.getByRole("button", { name: "Check the claim" }).click();

async function accessible(page: Page) {
  // Lily fades a button between its hover colours: measure the settled ones, not a blend of the two.
  await page.mouse.move(0, 0);
  await page.evaluate(() =>
    Promise.all(
      document.getAnimations().map((a) => a.finished.catch(() => undefined)),
    ),
  );
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations.map((v) => [v.id, v.nodes.map((n) => n.html)])).toEqual([]);
}

test("unknown cover stops a claim, and active cover lets it go", async ({
  page,
}) => {
  await open(page, "/");
  await fillClaim(page);
  await check(page);
  await expect(page.getByRole("status")).toContainText("not ready to send");
  await expect(
    page.getByRole("row", { name: /Missing: the cover's status/ }),
  ).toContainText("Stops the claim");
  await accessible(page);

  // The form kept what was typed, so one change is enough.
  await page.getByLabel("Status of the cover").selectOption("active");
  await check(page);
  await expect(page.getByRole("status")).toContainText("ready to send");
  await expect(page.getByRole("status")).toContainText("£125.50");
  await accessible(page);
});

test("a field that cannot be read is named and linked", async ({ page }) => {
  await open(page, "/");
  await fillClaim(page);
  await page.getByLabel("Amount for the line").first().fill("lots");
  await check(page);
  const summary = page.getByRole("alert", { name: "There is a problem" });
  await expect(summary).toBeFocused();
  await accessible(page);
  await summary.getByRole("link", { name: /Enter an amount/ }).click();
  await expect(page.locator("#amount_1")).toBeFocused();
  await expect(page.locator("#amount_1")).toHaveAttribute(
    "aria-invalid",
    "true",
  );
});

test("the service's refusal is shown", async ({ page }) => {
  await open(page, "/payment-plans");
  await page.getByLabel("Balance").fill("0.02");
  await page.getByLabel("Number of instalments").fill("3");
  await page.getByRole("button", { name: "Work out the plan" }).click();
  await expect(page.getByRole("alert")).toContainText("refused this");
});

test("a payment plan adds up", async ({ page }) => {
  await open(page, "/payment-plans");
  await page.getByLabel("Balance").fill("100");
  await page.getByLabel("Number of instalments").fill("3");
  await page.getByLabel("First instalment due").fill("2026-01-31");
  await page.getByRole("button", { name: "Work out the plan" }).click();
  await expect(page.getByRole("cell")).toHaveText([
    "31 January 2026",
    "£33.34",
    "28 February 2026",
    "£33.33",
    "31 March 2026",
    "£33.33",
  ]);
  await accessible(page);
});

test("nothing sent is no rate, not zero", async ({ page }) => {
  await open(page, "/measures");
  for (const [label, value] of [
    ["Claims sent", "0"],
    ["Claims accepted first time", "0"],
    ["Owed at the end", "500"],
    ["Charged in the period", "1000"],
    ["Days in the period", "90"],
  ] as const)
    await page.getByLabel(label).fill(value);
  await page.getByRole("button", { name: "Work out the measures" }).click();
  await expect(page.getByRole("status")).toContainText("there is no rate");
  await expect(page.getByRole("status")).toContainText("45.0 days");
  await accessible(page);
});

test("every page is accessible, narrow, themed and within its policy", async ({
  page,
}) => {
  const complaints: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error") complaints.push(m.text());
  });
  await page.setViewportSize({ width: 320, height: 800 });
  for (const path of ["/", "/payment-plans", "/measures"]) {
    await open(page, path);
    await accessible(page);
    expect(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= window.innerWidth,
      ),
      `${path} scrolls sideways`,
    ).toBe(true);
  }
  expect(complaints).toEqual([]);
});

test.describe("with no JavaScript", () => {
  test.use({ javaScriptEnabled: false });
  test("a claim is still checked", async ({ page }) => {
    await page.goto("/");
    await fillClaim(page);
    await check(page);
    await expect(page.getByRole("status")).toContainText("not ready to send");
    await expect(page.getByLabel("Claim reference")).toHaveValue("claim-1");
  });
});

test("a date is asked for with a date field, not a text box", async ({
  page,
}) => {
  await page.goto("/");
  for (const id of ["on", "valid_from", "valid_to", "date_1"])
    await expect(page.locator(`#${id}`)).toHaveAttribute("type", "date");
  await page.goto("/payment-plans");
  await expect(page.locator("#first_due")).toHaveAttribute("type", "date");
});

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

async function passesAxe(page: Page) {
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations).toEqual([]);
}

const calculate = (page: Page) =>
  page.getByRole("button", { name: "Calculate" }).click();

test("every page says it is not for clinical use and passes axe", async ({
  page,
}) => {
  for (const path of ["/", "/sofa", "/cam-icu", "/bundle", "/about"]) {
    const response = await page.goto(path);
    expect(response?.headers()["content-security-policy"]).toContain(
      "default-src 'self'",
    );
    await expect(page.getByText("Not for clinical use.")).toBeVisible();
    await passesAxe(page);
  }
});

test("the about page names the table and what is not built, and that no officer is named", async ({
  page,
}) => {
  await page.goto("/about");
  await expect(page.getByText("SOFA original")).toBeVisible();
  await expect(page.getByText("SOFA-2 (2025)")).toBeVisible();
  await expect(page.getByText("Clinical Safety Officer")).toContainText(
    "none is named",
  );
});

test("a SOFA form with only one value gives no total and a floor, never a zero", async ({
  page,
}) => {
  await page.goto("/sofa");
  await page.getByLabel("Glasgow Coma Scale").fill("7");
  await calculate(page);
  await expect(page.getByText("No total.")).toBeVisible();
  await expect(page.getByText("cannot be below 3")).toBeVisible();
  await expect(page.getByLabel("Glasgow Coma Scale")).toHaveValue("7");
  await passesAxe(page);
});

test("a number that is not a number stops the calculation and is named", async ({
  page,
}) => {
  await page.goto("/sofa");
  await page.getByLabel("Platelets").fill("1e3");
  await calculate(page);
  await expect(page.getByText("nothing was calculated").first()).toBeVisible();
  await expect(page.getByLabel("Platelets")).toHaveValue("1e3");
  await passesAxe(page);
});

test("a patient who cannot be roused is not a negative screen", async ({
  page,
}) => {
  await page.goto("/cam-icu");
  await page.getByLabel("RASS").selectOption("-4");
  await page.getByLabel("Feature 1").selectOption("false");
  await page.getByLabel("Feature 2").selectOption("false");
  await calculate(page);
  await expect(page.getByText("Cannot be assessed")).toBeVisible();
  await expect(page.getByText("Negative:")).toHaveCount(0);
  await passesAxe(page);
});

test("the RASS levels are offered in order", async ({ page }) => {
  await page.goto("/cam-icu");
  const offered = await page
    .getByLabel("RASS")
    .locator("option")
    .evaluateAll((all) => all.map((o) => (o as HTMLOptionElement).value));
  expect(offered.join(" ")).toBe(" -5 -4 -3 -2 -1 0 1 2 3 4");
});

test("a delirium screen can be positive", async ({ page }) => {
  await page.goto("/cam-icu");
  await page.getByLabel("RASS").selectOption("-1");
  await page.getByLabel("Feature 1").selectOption("true");
  await page.getByLabel("Feature 2").selectOption("true");
  await calculate(page);
  await expect(
    page.getByText("Positive: delirium screen positive."),
  ).toBeVisible();
});

test("a bundle nobody filled in is six unrecorded and not complete", async ({
  page,
}) => {
  await page.goto("/bundle");
  await calculate(page);
  await expect(page.getByText("Unrecorded: 6")).toBeVisible();
  await expect(page.getByText("The day is not complete.")).toBeVisible();
  await passesAxe(page);
});

test("not done without a reason is refused and named", async ({ page }) => {
  await page.goto("/bundle");
  await page
    .getByLabel("E: Early mobility and exercise", { exact: true })
    .selectOption("not_done");
  await calculate(page);
  await expect(page.getByText("Type the reason").first()).toBeVisible();
  await passesAxe(page);
});

test("works without JavaScript", async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto("/cam-icu");
  await page.getByLabel("RASS").selectOption("-5");
  await calculate(page);
  await expect(page.getByText("Cannot be assessed")).toBeVisible();
  await context.close();
});

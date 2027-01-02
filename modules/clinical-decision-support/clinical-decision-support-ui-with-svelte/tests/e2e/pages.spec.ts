import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

async function passesAxe(page: Page) {
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations).toEqual([]);
}

async function fillNormal(page: Page) {
  await page.goto("/news2");
  await page.getByLabel("Age in years").fill("40");
  await page.getByLabel("Respiration rate").fill("16");
  await page.getByLabel("SpO2 (%)").fill("98");
  await page.getByLabel("SpO2 scale").selectOption("1");
  await page.getByLabel("Air or oxygen").selectOption("false");
  await page.getByLabel("Systolic").fill("120");
  await page.getByLabel("Pulse").fill("70");
  await page.getByLabel("Consciousness").selectOption("alert");
  await page.getByLabel("Temperature").fill("37.0");
  await page.getByLabel("Pregnant").selectOption("false");
}

const calculate = (page: Page) =>
  page.getByRole("button", { name: "Calculate" }).click();

test("every page says it is not for clinical use and passes axe", async ({
  page,
}) => {
  for (const path of ["/", "/knowledge", "/news2"]) {
    const response = await page.goto(path);
    expect(response?.headers()["content-security-policy"]).toContain(
      "default-src 'self'",
    );
    await expect(page.getByText("Not for clinical use.")).toBeVisible();
    await passesAxe(page);
  }
});

test("a score is shown with its limits and its source", async ({ page }) => {
  await fillNormal(page);
  await calculate(page);
  const result = page.locator('section[aria-labelledby="result"]');
  await expect(result).toContainText("spinal cord injury");
  await expect(result).toContainText("Royal College of Physicians");
});

test("the knowledge page shows the source and that nobody has reviewed it", async ({
  page,
}) => {
  await page.goto("/knowledge");
  await expect(
    page.getByRole("link", { name: "Royal College of Physicians" }),
  ).toBeVisible();
  await expect(page.getByText("Nobody yet")).toHaveCount(3);
  await expect(page.getByText("Clinical Safety Officer")).toContainText(
    "none is named",
  );
});

test("a complete set is scored and what was typed stays", async ({ page }) => {
  await fillNormal(page);
  await calculate(page);
  await expect(page.getByText("NEWS2: 0.")).toBeVisible();
  await expect(page.getByLabel("Pulse")).toHaveValue("70");
  await expect(page.getByLabel("Consciousness")).toHaveValue("alert");
  await passesAxe(page);
});

test("a missing value gives no score, and what is already serious is shown", async ({
  page,
}) => {
  await fillNormal(page);
  await page.getByLabel("Pulse").fill("140");
  await page.getByLabel("Temperature").fill("");
  await calculate(page);
  await expect(page.getByText("No score.")).toBeVisible();
  await expect(page.getByText("cannot be below 3")).toBeVisible();
  await expect(page.getByRole("row", { name: /temperature/ })).toContainText(
    "not recorded",
  );
});

test("what is not a number is refused and named", async ({ page }) => {
  await fillNormal(page);
  await page.getByLabel("Pulse").fill("7o");
  await calculate(page);
  await expect(page.getByRole("alert")).toContainText("Pulse");
  const pulse = page.getByLabel("Pulse");
  await expect(pulse).toHaveAttribute("aria-invalid", "true");
  await expect(pulse).toHaveAccessibleDescription(/Type a number/);
  await page.getByRole("link", { name: /Pulse/ }).click();
  await expect(pulse).toBeFocused();
  await expect(page.getByText("NEWS2: ")).toHaveCount(0);
  await passesAxe(page);
});

test("Lily's theme follows the device", async ({ page, colorScheme }) => {
  await page.goto("/");
  const brightness = await page.evaluate(() => {
    const context = document.createElement("canvas").getContext("2d")!;
    context.fillStyle = getComputedStyle(document.body).backgroundColor;
    context.fillRect(0, 0, 1, 1);
    return context.getImageData(0, 0, 1, 1).data[0]!;
  });
  expect(brightness > 128).toBe(colorScheme === "light");
});

test.describe("without JavaScript", () => {
  test.use({ javaScriptEnabled: false });
  test("the form still works", async ({ page }) => {
    await fillNormal(page);
    await calculate(page);
    await expect(page.getByText("NEWS2: 0.")).toBeVisible();
    await expect(page.getByLabel("Consciousness")).toHaveValue("alert");
  });
});

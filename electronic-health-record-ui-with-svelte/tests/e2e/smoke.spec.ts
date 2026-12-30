import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "./fixtures";
import { THEME_COOKIE_URL } from "../../playwright.config";
import { PRODUCTION_STEPS } from "../../src/lib/path-to-production";
// A page in another locale has that locale's labels: find its controls by the words of its own table.
import { AR } from "../../src/lib/strings.ar";
import { DE } from "../../src/lib/strings.de";
import { FR } from "../../src/lib/strings.fr";

const RESULT = {
  score: 0.5,
  decision: "review",
  fields: [
    {
      field: "family_name",
      similarity: 1,
      weight: 0.25,
      note: "similarity 1.00",
    },
    {
      field: "sex",
      similarity: null,
      weight: 0.05,
      note: "sex unknown on one or both records",
    },
  ],
  deterministic: null,
  conflicts: ["given name not available to confirm the link"],
};

test("a bare URL gains the locale prefix", async ({ page }) => {
  await page.goto("/");
  // The browser here prefers `en-US`, which has a locale of its own.
  await expect(page).toHaveURL(/\/en-us\/?$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Electronic Health Record",
  );
  // CQ-79: it used to say there was no clinical record, which was no longer true.
  await expect(page.getByRole("main")).toContainText(
    "It has not been validated for clinical use, so do not rely on what it shows or on what it leaves out.",
  );
  await expect(page.getByRole("note")).toContainText("Not for clinical use");
  // H-101: this preview is not production, so it says it is not the live system (or that it does not say).
  await expect(page.getByTestId("environment")).toBeVisible();
});

// WL-8: Welsh has a full table of words (machine-written, not reviewed). The server renders it, and
// it stays Welsh after a client-side navigation; the axe audit runs on the Welsh page too.
test("cy-001 is rendered in Welsh, on the server and after navigating", async ({
  page,
  request,
}) => {
  const html = await (await request.get("/cy-001")).text();
  expect(html).toContain("Cofnod Iechyd Electronig");
  expect(html).toContain('lang="cy-001"');
  await page.goto("/cy-001");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Cofnod Iechyd Electronig",
  );
  await expect(
    page.getByRole("note").filter({ hasText: "Nid at ddefnydd clinigol" }),
  ).toBeVisible();
  // The Welsh is machine-written and unreviewed, and every page says so in English too (H-051).
  const machine = page.getByTestId("machine-translated");
  await expect(machine).toContainText("translated by machine");
  await expect(machine).toContainText("Peiriant a gyfieithodd");
  await expect(
    machine.getByRole("link", { name: "Read this page in English" }),
  ).toHaveAttribute("href", "/en-001");
  await page
    .getByRole("navigation", { name: "Main" })
    .getByRole("link", { name: "Cleifion" })
    .click();
  await expect(page).toHaveURL(/\/cy-001\/patients$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Dod o hyd i glaf",
  );
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
    .analyze();
  expect(results.violations).toEqual([]);
});

test("the language list in the header changes the language and keeps the page and query", async ({
  page,
}) => {
  await page.goto("/en-001/patients?q=zz");
  const header = page.locator("header.site");
  await header.getByLabel("Language").selectOption("cy-001");
  // Choosing alone does not move the page (WCAG 3.2.2); the button does.
  await expect(page).toHaveURL(/\/en-001\/patients\?q=zz$/);
  await header.getByRole("button", { name: "Change" }).click();
  await expect(page).toHaveURL(/\/cy-001\/patients\?q=zz$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Dod o hyd i glaf",
  );
  // Welsh is machine-written, and the page still says so (H-051).
  await expect(page.getByTestId("machine-translated")).toBeVisible();
  await page.goto("/cy-001/accessibility");
  await header.getByLabel("Iaith").selectOption("en-gb");
  await header.getByRole("button", { name: "Newid" }).click();
  await expect(page).toHaveURL(/\/en-gb\/accessibility$/);
  await expect(header.getByLabel("Language")).toHaveValue("en-gb");
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
    .analyze();
  expect(results.violations).toEqual([]);
});

test("English carries no machine-translation notice", async ({ page }) => {
  await page.goto("/en-001");
  await expect(page.getByTestId("machine-translated")).toHaveCount(0);
});

test("security headers are set", async ({ page }) => {
  const res = await page.goto("/en-001");
  const h = res!.headers();
  expect(h["x-content-type-options"]).toBe("nosniff");
  expect(h["x-frame-options"]).toBe("DENY");
  expect(h["content-security-policy"]).toContain("default-src 'self'");
});

for (const path of [
  "/en-001",
  "/en-001/patients",
  "/en-001/patients/new",
  "/en-001/patients/compare",
]) {
  test(`no axe violations on ${path}`, async ({ page }) => {
    await page.goto(path);
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
      .analyze();
    expect(results.violations).toEqual([]);
  });
}

// The policy in `vite.config.ts` allows one inline style by its hash, SvelteKit's own. If SvelteKit changes it, or a page
// sets a style attribute, the browser says so here.
for (const path of [
  "/en-001",
  "/en-001/patients",
  "/en-001/patients/new",
  "/en-001/patients/compare",
  "/en-001/privacy",
]) {
  test(`no content security policy violation on ${path}`, async ({ page }) => {
    await page.addInitScript(() => {
      const seen: string[] = [];
      Object.assign(window, { cspViolations: seen });
      document.addEventListener("securitypolicyviolation", (e) =>
        seen.push(`${e.effectiveDirective} ${e.blockedURI} ${e.sample}`),
      );
    });
    await page.goto(path);
    const seen = await page.evaluate(
      () => (window as unknown as { cspViolations: string[] }).cspViolations,
    );
    expect(seen).toEqual([]);
  });
}

test("compare shows the explainable result and 'not available', never zero", async ({
  page,
}) => {
  await page.route("**/api/proxy/api/patients/compare", (route) =>
    route.fulfill({ json: RESULT }),
  );
  await page.goto("/en-001/patients/compare");
  await page.getByLabel("Family name").first().fill("Smith");
  await page.getByRole("button", { name: "Compare" }).click();
  await expect(page.getByRole("heading", { level: 2 })).toContainText(
    "Needs human review",
  );
  await expect(page.getByRole("cell", { name: "not available" })).toBeVisible();
  await expect(
    page.getByText("given name not available to confirm the link"),
  ).toBeVisible();
});

test("editing either identity clears the comparison before the next request (H-001)", async ({
  page,
}) => {
  let requests = 0;
  await page.route("**/api/proxy/api/patients/compare", (route) => {
    requests++;
    return route.fulfill({ json: RESULT });
  });
  await page.goto("/en-001/patients/compare");
  const compare = page.getByRole("button", { name: "Compare" });
  const names = page.getByLabel("Family name");
  await names.first().fill("Smith");
  await names.last().fill("Smith");
  for (const [index, name] of ["Jones", "Other"].entries()) {
    await compare.click();
    const decision = page.getByRole("heading", { name: /Needs human review/ });
    await expect(decision).toBeVisible();
    await names.nth(index).fill(name);
    await expect(decision).toHaveCount(0);
    await expect(page.getByText("Score: 0.50")).toHaveCount(0);
    await expect(page.getByRole("table")).toHaveCount(0);
    await expect(
      page.getByText("given name not available to confirm the link"),
    ).toHaveCount(0);
    expect(requests).toBe(index + 1);
  }
});

test("comparison distinguishes an omitted similarity from a reported zero", async ({
  page,
}) => {
  await page.route("**/api/proxy/api/patients/compare", (route) =>
    route.fulfill({
      json: {
        ...RESULT,
        fields: [
          { field: "given_name", weight: 0.2, note: "Missing given name" },
          {
            field: "family_name",
            weight: 0.3,
            note: "Different names",
            similarity: 0,
          },
        ],
      },
    }),
  );
  await page.goto("/en-001/patients/compare");
  await page.getByRole("button", { name: "Compare" }).click();
  await expect(page.getByRole("cell", { name: "not available" })).toBeVisible();
  await expect(page.getByRole("cell", { name: "0.00" })).toBeVisible();
});

test("a failed comparison is announced", async ({ page }) => {
  await page.route("**/api/proxy/api/patients/compare", (route) =>
    route.fulfill({ status: 500, body: "x" }),
  );
  await page.goto("/en-001/patients/compare");
  await page.getByRole("button", { name: "Compare" }).click();
  await expect(page.getByRole("alert")).toHaveText("The comparison failed.");
});

// RFC 9116: the contact file is served at the root, as text, with no locale redirect.
test("security.txt is served at /.well-known/security.txt", async ({
  request,
}) => {
  const answer = await request.get("/.well-known/security.txt", {
    maxRedirects: 0,
  });
  expect(answer.status()).toBe(200);
  expect(answer.headers()["content-type"]).toMatch(/^text\/plain/);
  expect(await answer.text()).toMatch(/^Contact: mailto:/m);
});

// FH-10: sign-in is off here, so this is the error page itself; tests/unit/callback-secret.test.ts has the failed sign-in.
test("the page after a sign-in repeats neither its code nor its state", async ({
  request,
}) => {
  const answer = await request.get(
    "/auth/callback?code=MARKER-code&state=MARKER-state",
    { headers: { accept: "text/html" } },
  );
  expect(answer.status()).toBe(404);
  const html = await answer.text();
  expect(html).toContain("<html");
  expect(html).not.toContain("MARKER");
});

test("the proxy refuses paths outside /api", async ({ request }) => {
  expect((await request.get("/api/proxy/fhir/R4/Patient")).status()).toBe(404);
  expect((await request.get("/api/proxy/_health/live")).status()).toBe(404);
});

// CQ-38: the reasons a link cannot be automatic arrive as codes and are shown in the page's language
// (machine-written words, not reviewed); a code the page does not know shows its English text.
const WITH_CODES = {
  ...RESULT,
  conflicts: [
    "different verified national health numbers",
    "birth date not available to confirm the link",
    "a reason from a newer matcher",
  ],
  conflict_codes: [
    { code: "different_national_numbers" },
    { code: "field_unavailable", field: "birth_date" },
    { code: "brand_new_reason" },
  ],
};

for (const [locale, words, first, second] of [
  [
    "de-001",
    DE,
    "unterschiedliche geprüfte nationale Gesundheitsnummern",
    "Geburtsdatum nicht verfügbar, um die Verknüpfung zu bestätigen",
  ],
  [
    "ar-001",
    AR,
    "أرقام الصحة الوطنية الموثّقة مختلفة",
    "تاريخ الميلاد غير متوفر لتأكيد الربط",
  ],
] as const) {
  test(`compare shows the reasons in ${locale}, and an unknown code in English`, async ({
    page,
  }) => {
    await page.route("**/api/proxy/api/patients/compare", (route) =>
      route.fulfill({ json: WITH_CODES }),
    );
    await page.goto(`/${locale}/patients/compare`);
    await page.getByLabel(words.family).first().fill("Smith");
    await page.getByRole("button", { name: words.compare }).click();
    await expect(page.getByText(first, { exact: true })).toBeVisible();
    await expect(page.getByText(second, { exact: true })).toBeVisible();
    await expect(
      page.getByText("a reason from a newer matcher", { exact: true }),
    ).toBeVisible();
    await expect(
      page.getByText("different verified national health numbers"),
    ).toHaveCount(0);
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
      .analyze();
    expect(results.violations).toEqual([]);
  });
}

test("registering shows a possible duplicate's reasons in French", async ({
  page,
}) => {
  const patient = {
    id: "11111111-1111-4111-8111-111111111111",
    names: [{ family: "Smith", given: ["Ann"] }],
    birth_date: "1980-03-14",
    sex: "female",
    identifiers: [],
    addresses: [],
    telecom: [],
  };
  await page.route("**/api/proxy/api/patients", (route) =>
    route.fulfill({
      status: 409,
      json: {
        detail: "possible duplicate",
        candidates: [
          {
            existing: { id: patient.id, version: 1, author: "x", patient },
            score: 0.9,
            decision: "review",
            fields: [],
            deterministic: null,
            conflicts: ["names sound alike but are spelled differently"],
            conflict_codes: [{ code: "names_sound_alike" }],
          },
        ],
      },
    }),
  );
  await page.goto("/fr-001/patients/new");
  await page.getByLabel(FR.family).fill("Smyth");
  await page.getByRole("button", { name: FR.register, exact: true }).click();
  await expect(
    page.getByText(
      "les noms se prononcent de façon proche mais s'écrivent différemment",
    ),
  ).toBeVisible();
});

// PR-7: what production means, and one disabled Lily slider per line of the evidence checklist, each with its
// estimate as text too. The warning banner on every page links here, and its words are unchanged.
test("the path to production lists each line with its estimate", async ({
  page,
}) => {
  await page.goto("/en-001/path-to-production");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Path to production",
  );
  await expect(page.getByText(/^Production means/)).toBeVisible();
  const steps = page.getByTestId("production-step");
  await expect(steps).toHaveCount(PRODUCTION_STEPS.length);
  const sliders = page.getByRole("slider");
  await expect(sliders).toHaveCount(PRODUCTION_STEPS.length);
  for (const [i, step] of PRODUCTION_STEPS.entries()) {
    await expect(sliders.nth(i)).toHaveValue(String(step.estimate));
    await expect(sliders.nth(i)).toBeDisabled();
    await expect(steps.nth(i)).toContainText(`${step.estimate}%`);
  }
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
    .analyze();
  expect(results.violations).toEqual([]);
});

test("the warning banner links to the path to production", async ({ page }) => {
  await page.goto("/en-001/patients");
  const note = page.getByRole("note").first();
  await expect(note).toContainText(
    "Not for clinical use. Do not enter real patient data.",
  );
  await note.getByRole("link", { name: "Path to production" }).click();
  await expect(page).toHaveURL(/\/en-001\/path-to-production$/);
});

// TH-1: the page follows the device's light or dark setting, so the dark project's axe runs check the dark theme,
// not the light one again.
test("the theme follows the device's light or dark setting", async ({
  page,
}, info) => {
  await page.goto("/en-001");
  const background = await page.evaluate(
    () => getComputedStyle(document.body).backgroundColor,
  );
  const dark = info.project.use.colorScheme === "dark";
  expect(background).toBe(dark ? "rgb(20, 22, 26)" : "rgb(255, 255, 255)");
});

// TH-1: the theme control, Lily's ThemePicker as a native select. A choice applies at once, is kept for the next
// page (the server puts it on <html>, so there is no flash of the other theme), and "Follow this device" hands the
// decision back to the browser.
const LIGHT_BG = "rgb(255, 255, 255)";
const DARK_BG = "rgb(20, 22, 26)";
const background = (page: import("@playwright/test").Page) =>
  page.evaluate(() => getComputedStyle(document.body).backgroundColor);
/** The <html> tag the server sends, before any script runs. */
const servedHtmlTag = async (page: import("@playwright/test").Page) =>
  ((await (await page.request.get("/en-001")).text()).match(/<html[^>]*>/) ?? [
    "",
  ])[0];

// CQ-41: a deployment that turns the theme cookie on.
test.describe("with EHR_THEME_COOKIE on", () => {
  test.use({ baseURL: THEME_COOKIE_URL });

  test("the theme control overrides the device, keeps the choice, and can follow the device again", async ({
    page,
    context,
  }, info) => {
    const deviceDark = info.project.use.colorScheme === "dark";
    const device = deviceDark ? DARK_BG : LIGHT_BG;
    const deviceTheme = deviceDark ? "dark" : "light";
    const other = deviceDark ? "light" : "dark";
    const stylesheets: number[] = [];
    page.on("response", (r) => {
      if (r.url().includes("/themes/")) stylesheets.push(r.status());
    });
    await page.goto("/en-001");
    const control = page.getByLabel("Theme");
    await expect(control).toHaveValue("system");
    await expect(page.locator("html")).toHaveAttribute(
      "data-theme",
      deviceTheme,
    );
    expect(await background(page)).toBe(device);
    // A first visit keeps nothing: no cookie until the user chooses.
    expect((await context.cookies()).some((c) => c.name === "ehr-theme")).toBe(
      false,
    );

    await control.selectOption(other);
    await expect
      .poll(() => background(page))
      .toBe(deviceDark ? LIGHT_BG : DARK_BG);
    expect(
      (await context.cookies()).find((c) => c.name === "ehr-theme")?.value,
    ).toBe(other);
    expect(await servedHtmlTag(page)).toContain(`data-theme="${other}"`);
    await page.reload();
    await expect(page.locator("html")).toHaveAttribute("data-theme", other);
    await expect(page.getByLabel("Theme")).toHaveValue(other);
    expect(await background(page)).toBe(deviceDark ? LIGHT_BG : DARK_BG);
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
      .analyze();
    expect(results.violations).toEqual([]);

    await page.getByLabel("Theme").selectOption("system");
    await expect.poll(() => background(page)).toBe(device);
    expect(await servedHtmlTag(page)).not.toMatch(/data-theme/);
    await page.reload();
    await expect(page.locator("html")).toHaveAttribute(
      "data-theme",
      deviceTheme,
    );
    expect(await background(page)).toBe(device);
    expect(stylesheets.length).toBeGreaterThan(0);
    expect(stylesheets.every((s) => s === 200 || s === 304)).toBe(true);
  });

  test("a forged or old theme cookie is read as following the device", async ({
    page,
    context,
    baseURL,
  }, info) => {
    for (const value of ['"><script>', "device", "..%2Fx"]) {
      await context.addCookies([{ name: "ehr-theme", value, url: baseURL! }]);
      expect(await servedHtmlTag(page)).not.toMatch(/data-theme/);
      await page.goto("/en-001");
      await expect(page.getByLabel("Theme")).toHaveValue("system");
      expect(await background(page)).toBe(
        info.project.use.colorScheme === "dark" ? DARK_BG : LIGHT_BG,
      );
    }
  });

  test("the privacy notice lists the theme cookie", async ({ page }) => {
    await page.goto("/en-001/privacy");
    await expect(
      page.getByRole("rowheader", { name: "ehr-theme" }),
    ).toBeVisible();
    await expect(page.getByTestId("privacy-row")).toHaveCount(6);
  });
});

// CQ-41: the default. A choice holds while the person moves between pages, and nothing is kept for the next visit.
test("with no theme cookie turned on, a choice of theme is kept nowhere and an old cookie is not read", async ({
  page,
  context,
  baseURL,
}, info) => {
  const deviceDark = info.project.use.colorScheme === "dark";
  const other = deviceDark ? "light" : "dark";
  const changed = deviceDark ? LIGHT_BG : DARK_BG;
  const sets: string[] = [];
  page.on("response", async (r) => {
    const header = await r.headerValue("set-cookie").catch(() => null);
    if (header) sets.push(header);
  });
  await page.goto("/en-001/path-to-production");
  await expect(page.locator("html")).toHaveAttribute(
    "data-theme",
    deviceDark ? "dark" : "light",
  );
  await page.getByLabel("Theme").selectOption(other);
  await expect.poll(() => background(page)).toBe(changed);
  // To another page without loading the document again: the choice still holds.
  await page
    .getByRole("contentinfo")
    .getByRole("link", { name: "Privacy" })
    .click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Privacy");
  await expect(page.getByLabel("Theme")).toHaveValue(other);
  expect(await background(page)).toBe(changed);
  expect(
    (await context.cookies()).filter((c) => c.name === "ehr-theme"),
  ).toEqual([]);

  await page.reload();
  await expect(page.getByLabel("Theme")).toHaveValue("system");
  expect(await background(page)).toBe(deviceDark ? DARK_BG : LIGHT_BG);

  // One left by an earlier version, or from when the setting was on.
  await context.addCookies([
    { name: "ehr-theme", value: other, url: baseURL! },
  ]);
  expect(await servedHtmlTag(page)).not.toMatch(/data-theme/);
  await page.reload();
  await expect(page.getByLabel("Theme")).toHaveValue("system");
  expect(sets.filter((s) => s.includes("ehr-theme"))).toEqual([]);
});

// The privacy notice: linked from every page's footer, listing everything the app keeps in the browser.
test("every page's footer links to the privacy notice, which lists what is kept and passes axe", async ({
  page,
}) => {
  for (const path of ["/en-001", "/en-001/path-to-production"]) {
    await page.goto(path);
    const link = page
      .getByRole("contentinfo")
      .getByRole("link", { name: "Privacy" });
    await expect(link).toHaveAttribute("href", "/en-001/privacy");
  }
  await page
    .getByRole("contentinfo")
    .getByRole("link", { name: "Privacy" })
    .click();
  await expect(page).toHaveURL(/\/en-001\/privacy$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Privacy");
  const table = page.getByRole("table", {
    name: "Cookies and storage this app uses",
  });
  for (const name of [
    "locale",
    "ehr.purpose",
    "ehr.draft",
    "ehr_login",
    "ehr_session",
  ])
    await expect(table.getByRole("rowheader", { name })).toBeVisible();
  // The theme cookie is off here, as it is by default (CQ-41).
  await expect(page.getByTestId("privacy-row")).toHaveCount(5);
  await expect(table.getByText("ehr-theme")).toHaveCount(0);
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
    .analyze();
  expect(results.violations).toEqual([]);
});

// NA-19: the keyboard's way past the menu, which the accessibility page names.
test("the first Tab reaches Skip to main content, which moves past the menu", async ({
  page,
}) => {
  await page.goto("/en-001/privacy");
  await page.keyboard.press("Tab");
  const skip = page.getByRole("link", { name: "Skip to main content" });
  await expect(skip).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#main$/);
  // The next Tab lands inside the main content, not on the menu.
  await page.keyboard.press("Tab");
  const inMain = await page.evaluate(
    () =>
      document.getElementById("main")?.contains(document.activeElement) ??
      false,
  );
  expect(inMain).toBe(true);
});

// NA-19: the accessibility page, linked from every page's footer, lists each feature and passes axe.
test("every page's footer links to the accessibility page, which lists each feature and passes axe", async ({
  page,
}) => {
  for (const path of ["/en-001", "/en-001/privacy"]) {
    await page.goto(path);
    await expect(
      page
        .getByRole("contentinfo")
        .getByRole("link", { name: "Accessibility" }),
    ).toHaveAttribute("href", "/en-001/accessibility");
  }
  await page.goto("/en-001/accessibility");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Accessibility",
  );
  await expect(page.getByTestId("a11y-feature")).toHaveCount(7);
  await expect(
    page.getByText("Skip to main content, takes you past the menu"),
  ).toBeVisible();
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
    .analyze();
  expect(results.violations).toEqual([]);
  await page.goto("/cy-001/accessibility");
  await expect(page.getByTestId("machine-translated")).toBeVisible();
});

test("the privacy notice is in Welsh on a Welsh page, marked as machine-written", async ({
  page,
}) => {
  await page.goto("/cy-001/privacy");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Preifatrwydd",
  );
  await expect(page.getByTestId("machine-translated")).toBeVisible();
  await expect(
    page.getByRole("contentinfo").getByRole("link", { name: "Preifatrwydd" }),
  ).toHaveAttribute("href", "/cy-001/privacy");
});

test("an answer that is slow to come is said, and unsaid when it comes", async ({
  page,
}) => {
  let answer: (() => Promise<void>) | undefined;
  await page.route("**/api/proxy/api/patients?**", (route) => {
    answer = () =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ results: [], limit: 50 }),
      });
  });
  await page.goto("/en-001/patients");
  await page.getByLabel("Family name").fill("Smith");
  await page.getByRole("button", { name: "Search" }).click();
  const notice = page.getByText("The server is slow to answer.");
  await expect(notice).toBeHidden();
  // VC-4: after five seconds, and not before.
  await expect(notice).toBeVisible({ timeout: 15_000 });
  await expect(notice).toContainText("do not take anything missing from it");
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
    .analyze();
  expect(results.violations).toEqual([]);
  expect(answer).toBeDefined();
  await answer?.();
  await expect(notice).toBeHidden();
});

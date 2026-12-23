import { describe, it, expect, vi } from "vitest";

// The i18n module reads `$app/environment`'s `browser`; stub it to the SSR
// value so the module loads under jsdom without a real SvelteKit runtime.
vi.mock("$app/environment", () => ({ browser: false }));

import {
  LOCALES,
  STRING_KEYS,
  STRINGS_BY_LOCALE,
  LOCALE_LABELS,
  DEFAULT_LOCALE,
  isRtl,
  translate,
  i18n,
} from "../../src/lib/i18n.svelte";

describe("i18n catalog", () => {
  it("supports exactly the listed locales, sorted by code", () => {
    expect([...LOCALES]).toEqual(
      (
        "ar-001 ar-dz ar-eg bn-001 bn-bd bn-in cy-001 cy-ar cy-gb da-001 da-dk da-gl " +
        "de-001 de-at de-de en-001 en-gb en-us es-001 es-es es-mx et-001 et-ee fi-001 fi-fi " +
        "fr-001 fr-ca fr-fr hi-001 hi-in hi-np id-001 id-id id-my is-001 is-is it-001 it-it " +
        "ja-001 ja-jp ko-001 ko-kr nl-001 nl-nl pt-001 pt-br pt-pt ru-001 ru-by ru-ru " +
        "sv-001 sv-se sw-001 sw-tz th-001 th-th tr-001 tr-tr ur-001 ur-in ur-pk " +
        "vi-001 vi-vn zh-001 zh-cn zh-tw"
      ).split(" "),
    );
    expect(DEFAULT_LOCALE).toBe("en-001");
  });

  it("has full coverage: every key in every locale, same placeholders", () => {
    expect(STRING_KEYS.length).toBeGreaterThan(0);
    const slots = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort();
    for (const locale of LOCALES) {
      const table = STRINGS_BY_LOCALE[locale];
      // No missing or extra keys against the English source of truth.
      expect(Object.keys(table).sort(), locale).toEqual([...STRING_KEYS].sort());
      for (const key of STRING_KEYS) {
        expect(table[key], `${locale} missing ${key}`).toBeTruthy();
        expect(slots(table[key]!), `${locale} ${key}`).toEqual(
          slots(STRINGS_BY_LOCALE["en-001"][key]!),
        );
      }
    }
  });

  it("keeps the files in locales/ in key parity", () => {
    const files = import.meta.glob<Record<string, string>>(
      "../../src/lib/locales/*.json",
      { eager: true, import: "default" },
    );
    const partial = ["en-us", "fr-ca", "pt-br"];
    expect(Object.keys(files).length).toBe(21);
    for (const [path, table] of Object.entries(files)) {
      const name = path.split("/").pop()!.replace(".json", "");
      const keys = Object.keys(table);
      for (const k of keys) expect(STRING_KEYS, `${name} ${k}`).toContain(k);
      if (!partial.includes(name))
        expect(keys.length, name).toBe(STRING_KEYS.length);
    }
  });

  it("gives regional locales their own wording where it differs", () => {
    expect(translate("splash.benefits.2.body", "en-us")).toContain(
      "Enrollments",
    );
    expect(translate("splash.benefits.2.body", "en-gb")).toContain(
      "Enrolments",
    );
    expect(translate("share.email", "fr-ca")).toContain("courriel");
    expect(translate("share.email", "pt-br")).not.toBe("");
    expect(translate("list.title", "zh-tw")).not.toBe(
      translate("list.title", "zh-cn"),
    );
  });

  it("has a human label for every locale", () => {
    for (const locale of LOCALES) {
      expect(LOCALE_LABELS[locale]).toBeTruthy();
    }
  });

  it("labels -001 locales by language only, never with parentheses", () => {
    for (const [code, label] of Object.entries(LOCALE_LABELS)) {
      expect(label).not.toMatch(/[()]/);
      if (code.endsWith("-001")) expect(label).not.toContain(" - ");
    }
    expect(LOCALE_LABELS["zh-cn"]).toBe("中文 - 中国");
    expect(LOCALE_LABELS["zh-tw"]).toBe("中文 - 台灣");
  });

  it("spot-checks a non-Latin locale (zh-cn)", () => {
    expect(translate("list.title", "zh-cn")).toBe("护理路径");
    expect(translate("form.save", "zh-cn")).toBe("保存");
  });

  it("marks Arabic and Urdu as RTL, others LTR", () => {
    expect(isRtl("ar-001")).toBe(true);
    expect(isRtl("ar-EG")).toBe(true); // region subtag tolerated
    expect(isRtl("ar")).toBe(true);
    for (const l of ["ar-dz", "ar-eg", "ur-001", "ur-in", "ur-pk", "ur"])
      expect(isRtl(l), l).toBe(true);
    expect(isRtl("en-001")).toBe(false);
    expect(isRtl("zh-cn")).toBe(false);
    expect(isRtl("fr-001")).toBe(false);
  });

  it("falls back to English for a missing target translation", () => {
    // An unknown locale falls back to the English table.
    expect(translate("list.title", "xx" as never)).toBe(
      translate("list.title", "en-001"),
    );
  });

  it("uses Title Case for the copy-link label", () => {
    expect(translate("share.copyLink", "en-001")).toBe("Copy Link");
  });

  it("normalises to an exact locale, else the language's default", () => {
    for (const [raw, expected] of [
      ["en_US", "en-us"],
      ["en-AU", "en-001"],
      ["es-MX", "es-mx"],
      ["es-AR", "es-001"],
      ["de", "de-001"],
      ["de-CH", "de-001"],
      ["de-DE", "de-de"],
      ["pt", "pt-001"],
      ["zh", "zh-cn"],
      ["zh-SG", "zh-cn"],
      ["ZH-CN", "zh-cn"],
      ["zh-TW", "zh-tw"],
      ["ja", "ja-001"],
      ["xx", "en-001"],
    ] as const) {
      i18n.set(raw);
      expect(i18n.locale, raw).toBe(expected);
    }
  });
});

// /tour is a public walkthrough: every locale must carry the intro, six
// workflow sections of exactly four steps, and the generic opener, so the
// page never renders a raw key.
describe("tour catalog", () => {
  const keys = [
    "nav.tour",
    "splash.hero.tour",
    "tour.head",
    "tour.toc",
    "tour.open",
    "tour.top",
    "tour.intro",
    ...["start", "s1", "s2", "s3", "s4", "s5", "s6"].flatMap((s) => [
      `tour.${s}.title`,
      `tour.${s}.summary`,
      ...[1, 2, 3, 4].map((n) => `tour.${s}.step.${n}`),
    ]),
  ];
  it("has every tour key non-empty in every locale", () => {
    for (const locale of LOCALES) {
      for (const k of keys) {
        const v = (STRINGS_BY_LOCALE[locale] as Record<string, string>)[k];
        expect(v, `${locale} ${k}`).toBeTruthy();
      }
    }
  });
});

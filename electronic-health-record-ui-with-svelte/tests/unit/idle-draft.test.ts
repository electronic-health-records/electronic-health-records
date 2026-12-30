import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  captureDraft,
  clearDraft,
  DRAFT_TTL_MS,
  restoreDraft,
  saveDraft,
  STORAGE_KEY,
  takeDraft,
} from "../../src/lib/idle-draft";
import { watchTyping } from "../../src/lib/typed";

const pageState = vi.hoisted(() => ({
  params: {},
  data: {
    locale: "en-001",
    signIn: {
      enabled: true,
      subject: "clinician-a" as string | null,
      name: "Dr A" as string | null,
      idleSeconds: 900 as number | null,
    },
  },
  url: new URL("http://x/en-001/patients/p1"),
}));
vi.mock("$app/state", () => ({ page: pageState }));
vi.mock("$app/navigation", () => ({
  afterNavigate: vi.fn(),
  beforeNavigate: vi.fn(),
  goto: vi.fn(),
}));
vi.mock("$app/env", () => ({ browser: true }));

import Layout from "../../src/routes/+layout.svelte";
import { noteActivity } from "../../src/lib/idle";

// AD-51, H-025: when the idle session limit ends a page, the same person gets their unsaved typing back after
// signing in again on that page, and nobody else does.
describe("idle draft storage rules (AD-51, H-025)", () => {
  beforeEach(() => {
    sessionStorage.clear();
  });

  it("captures only modified non-sensitive fields and restores them once for the same subject and path", () => {
    const root = document.createElement("div");
    root.innerHTML = `
      <input id="note" value="" />
      <input id="untouched" value="initial" />
      <input id="flag" type="checkbox" />
      <input id="secret" type="password" />
      <input id="upload" type="file" />
    `;
    document.body.appendChild(root);
    const typing = watchTyping(root);

    const note = root.querySelector<HTMLInputElement>("#note")!;
    const flag = root.querySelector<HTMLInputElement>("#flag")!;
    const secret = root.querySelector<HTMLInputElement>("#secret")!;

    note.focus();
    note.value = "Draft clinical note";
    note.dispatchEvent(new Event("input", { bubbles: true }));
    flag.checked = true;
    flag.dispatchEvent(new Event("input", { bubbles: true }));
    secret.value = "top-secret";
    secret.dispatchEvent(new Event("input", { bubbles: true }));

    const draft = captureDraft(
      root,
      typing.fields(),
      "clinician-a",
      "/en-001/patients/p1",
      1_000,
    );
    expect(draft).not.toBeNull();
    expect(draft!.fields.map((f) => f.key)).toEqual(["id:note", "id:flag"]);
    saveDraft(sessionStorage, draft);

    // Waiting while signed out keeps the draft until TTL so the same person can sign back in.
    expect(
      takeDraft(sessionStorage, null, "/en-001/patients/p1", 2_000),
    ).toBeNull();
    expect(sessionStorage.getItem(STORAGE_KEY)).not.toBeNull();

    // Same person, same page: restored once and immediately cleared from storage.
    const taken = takeDraft(
      sessionStorage,
      "clinician-a",
      "/en-001/patients/p1",
      2_000,
    );
    expect(taken).toEqual(draft);
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();

    // Apply onto a freshly rendered page and verify input events fire.
    const fresh = document.createElement("div");
    fresh.innerHTML = `
      <input id="note" value="" />
      <input id="flag" type="checkbox" />
    `;
    let inputFired = 0;
    fresh.addEventListener("input", () => inputFired++);
    const stop = restoreDraft(fresh, taken!);
    expect(fresh.querySelector<HTMLInputElement>("#note")!.value).toBe(
      "Draft clinical note",
    );
    expect(fresh.querySelector<HTMLInputElement>("#flag")!.checked).toBe(true);
    expect(inputFired).toBe(2);
    stop();
    typing.stop();
    root.remove();
  });

  it("discards the draft immediately when a different person signs in or on another patient page", () => {
    const draft = {
      subject: "clinician-a",
      path: "/en-001/patients/p1",
      savedAt: 1_000,
      fields: [
        { key: "id:note", kind: "value" as const, value: "Private PHI" },
      ],
    };

    saveDraft(sessionStorage, draft);
    expect(
      takeDraft(sessionStorage, "clinician-b", "/en-001/patients/p1", 2_000),
    ).toBeNull();
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();

    saveDraft(sessionStorage, draft);
    expect(
      takeDraft(sessionStorage, "clinician-a", "/en-001/patients/p2", 2_000),
    ).toBeNull();
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();

    saveDraft(sessionStorage, draft);
    expect(
      takeDraft(
        sessionStorage,
        "clinician-a",
        "/en-001/patients/p1",
        1_000 + DRAFT_TTL_MS + 1,
      ),
    ).toBeNull();
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();

    saveDraft(sessionStorage, draft);
    clearDraft(sessionStorage);
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();
  });

  it("handles name-based fields, invalid payloads, storage errors, and async-mounted sections", async () => {
    const root = document.createElement("div");
    root.innerHTML = `
      <input name="dose" value="0.50" />
      <input name="dose" value="second" />
      <input value="unnamed" />
    `;
    document.body.appendChild(root);
    const inputs = root.querySelectorAll<HTMLInputElement>("input");

    // Empty subject or no usable fields yields null; saveDraft(null) clears storage.
    expect(captureDraft(root, inputs, "", "/p1", 1_000)).toBeNull();
    expect(captureDraft(root, [inputs[2]], "u1", "/p1", 1_000)).toBeNull();

    // Name-based keying distinguishes multiple inputs with the same name and ignores duplicates.
    const named = captureDraft(
      root,
      [inputs[0], inputs[0], inputs[1], inputs[2]],
      "u1",
      "/p1",
      1_000,
    );
    expect(named!.fields.map((f) => f.key)).toEqual([
      "name:input:dose:0",
      "name:input:dose:1",
    ]);

    saveDraft(sessionStorage, named);
    saveDraft(sessionStorage, null);
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();

    // Corrupt or malformed stored payloads are discarded safely.
    for (const bad of [
      "{not json",
      "null",
      JSON.stringify({ subject: "", path: "/p1", savedAt: 1, fields: [] }),
      JSON.stringify({
        subject: "u1",
        path: "/p1",
        savedAt: 1,
        fields: [null],
      }),
      JSON.stringify({
        subject: "u1",
        path: "/p1",
        savedAt: 1,
        fields: [{ key: 42, kind: "value", value: "x" }],
      }),
      JSON.stringify({
        subject: "u1",
        path: "/p1",
        savedAt: 1,
        fields: [{ key: "id:x", kind: "other", value: "x" }],
      }),
    ]) {
      sessionStorage.setItem(STORAGE_KEY, bad);
      expect(takeDraft(sessionStorage, "u1", "/p1", 2_000)).toBeNull();
      expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();
    }

    // Throwing storage never throws out of saveDraft / takeDraft / clearDraft.
    const broken = {
      getItem: () => {
        throw new Error("denied");
      },
      setItem: () => {
        throw new Error("quota");
      },
      removeItem: () => {
        throw new Error("denied");
      },
    } as unknown as Storage;
    expect(() => saveDraft(broken, named)).not.toThrow();
    expect(() => clearDraft(broken)).not.toThrow();
    expect(takeDraft(broken, "u1", "/p1", 2_000)).toBeNull();

    // Async-mounted fields are restored once they appear, and unknown/bad keys stop on timeout.
    const container = document.createElement("div");
    const stop1 = restoreDraft(container, named!, 500);
    const late0 = document.createElement("input");
    late0.name = "dose";
    const late1 = document.createElement("input");
    late1.name = "dose";
    container.append(late0, late1);
    await new Promise((r) => setTimeout(r, 10));
    expect(late0.value).toBe("0.50");
    expect(late1.value).toBe("second");
    stop1();

    // Malformed keys stay pending until the timeout disconnects the observer.
    const stop2 = restoreDraft(
      container,
      {
        subject: "u1",
        path: "/p1",
        savedAt: 1_000,
        fields: [
          { key: "badkey", kind: "value", value: "x" },
          { key: "name:bad", kind: "value", value: "x" },
          { key: "name:input:dose:-1", kind: "value", value: "x" },
        ],
      },
      15,
    );
    await new Promise((r) => setTimeout(r, 30));
    stop2();
    root.remove();
  });
});

describe("Layout idle timeout draft round-trip (AD-51, H-025)", () => {
  beforeEach(() => {
    sessionStorage.clear();
    vi.useFakeTimers({ now: 1_000_000_000 });
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => new Response("{}", { status: 404 })),
    );
  });

  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
    sessionStorage.clear();
  });

  const mountPage = (subject: string, name: string) => {
    pageState.data = {
      locale: "en-001",
      signIn: { enabled: true, subject, name, idleSeconds: 900 },
    };
    pageState.url = new URL("http://x/en-001/patients/p1");
    return render(Layout, {
      children: createRawSnippet(() => ({
        render: () => '<label>Note <input id="note" /></label>',
      })),
    });
  };

  it("returns the typing to the same person after signing in again, and never to another person", async () => {
    mountPage("clinician-a", "Dr A");
    await vi.advanceTimersByTimeAsync(0);
    const input = document.querySelector<HTMLInputElement>("#note")!;
    await fireEvent.focusIn(input);
    await fireEvent.input(input, { target: { value: "unsaved allergy note" } });

    // Reach the idle limit: page hides so no PHI stays on screen, and draft is saved for clinician-a.
    noteActivity(Date.now() - 800_000);
    await vi.advanceTimersByTimeAsync(120_000);
    expect(document.querySelector("#note")).toBeNull();
    expect(sessionStorage.getItem(STORAGE_KEY)).toContain(
      "unsaved allergy note",
    );

    // Another person signs in on the same workstation/tab: gets nothing, and the draft is deleted.
    cleanup();
    noteActivity(Date.now());
    mountPage("clinician-b", "Dr B");
    await vi.advanceTimersByTimeAsync(0);
    expect(document.querySelector<HTMLInputElement>("#note")!.value).toBe("");
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();

    // Repeat the idle timeout for clinician-a, then clinician-a signs back in: typing returns once.
    cleanup();
    noteActivity(Date.now());
    mountPage("clinician-a", "Dr A");
    await vi.advanceTimersByTimeAsync(0);
    const input2 = document.querySelector<HTMLInputElement>("#note")!;
    await fireEvent.focusIn(input2);
    await fireEvent.input(input2, { target: { value: "keep this note" } });
    noteActivity(Date.now() - 800_000);
    await vi.advanceTimersByTimeAsync(120_000);
    expect(document.querySelector("#note")).toBeNull();
    expect(screen.getByRole("link", { name: "Sign in" })).toBeTruthy();

    cleanup();
    noteActivity(Date.now());
    mountPage("clinician-a", "Dr A");
    await vi.advanceTimersByTimeAsync(0);
    expect(document.querySelector<HTMLInputElement>("#note")!.value).toBe(
      "keep this note",
    );
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();
  });
});

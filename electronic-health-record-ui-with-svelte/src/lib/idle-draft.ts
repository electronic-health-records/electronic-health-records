// Unsaved form typing held across an idle sign-out (AD-51, H-025).
//
// When the idle limit hits on a signed-in page, the page is still hidden so an unattended screen shows no PHI,
// and any fields the user changed are kept in tab-only `sessionStorage` bound to their immutable subject and
// exact URL path for at most 30 minutes. When the same person signs back in on that page, the typing is put
// back once and deleted; if anyone else signs in, signs out, moves to another page, or closes the tab, it is
// deleted immediately and never shown. Password and file inputs are never captured.

import type { Field } from "./typed.js";

/** `sessionStorage` key; listed in `src/lib/privacy.ts` and checked by `tests/unit/privacy.test.ts`. */
export const STORAGE_KEY = "ehr.draft";

/** How long a draft may wait for the same person to sign back in (30 minutes). */
export const DRAFT_TTL_MS = 30 * 60 * 1000;

export interface SavedField {
  key: string;
  kind: "check" | "value";
  value: string | boolean;
}

export interface SavedDraft {
  subject: string;
  path: string;
  savedAt: number;
  fields: SavedField[];
}

function isSensitive(f: Field): boolean {
  return (
    f instanceof HTMLInputElement &&
    (f.type === "password" || f.type === "file")
  );
}

function isCheck(f: Field): f is HTMLInputElement {
  return (
    f instanceof HTMLInputElement &&
    (f.type === "checkbox" || f.type === "radio")
  );
}

/** A stable key for a field inside `root`, preferring `id` and falling back to tag + `name` + index. */
function fieldKey(root: HTMLElement, f: Field): string | null {
  if (f.id) return `id:${f.id}`;
  if (!f.name) return null;
  const tag = f.tagName.toLowerCase();
  const same = [
    ...root.querySelectorAll<Field>(`${tag}[name="${CSS.escape(f.name)}"]`),
  ];
  const idx = same.indexOf(f);
  return idx >= 0 ? `name:${tag}:${f.name}:${idx}` : null;
}

function findField(root: HTMLElement, key: string): Field | null {
  if (key.startsWith("id:")) {
    const id = key.slice(3);
    const el = root.querySelector<Field>(`[id="${CSS.escape(id)}"]`);
    return el ?? null;
  }
  if (key.startsWith("name:")) {
    const rest = key.slice(5);
    const first = rest.indexOf(":");
    const last = rest.lastIndexOf(":");
    if (first <= 0 || last <= first) return null;
    const tag = rest.slice(0, first);
    const name = rest.slice(first + 1, last);
    const idx = Number(rest.slice(last + 1));
    if (!Number.isInteger(idx) || idx < 0) return null;
    const matches = root.querySelectorAll<Field>(
      `${tag}[name="${CSS.escape(name)}"]`,
    );
    return matches[idx] ?? null;
  }
  return null;
}

/** Capture only modified, still-connected, non-sensitive fields inside `root`. */
export function captureDraft(
  root: HTMLElement,
  modified: Iterable<Field>,
  subject: string,
  path: string,
  now = Date.now(),
): SavedDraft | null {
  if (!subject) return null;
  const fields: SavedField[] = [];
  const seen = new Set<string>();
  for (const f of modified) {
    if (!f.isConnected || isSensitive(f)) continue;
    const key = fieldKey(root, f);
    if (!key || seen.has(key)) continue;
    seen.add(key);
    fields.push(
      isCheck(f)
        ? { key, kind: "check", value: f.checked }
        : { key, kind: "value", value: f.value },
    );
  }
  return fields.length > 0 ? { subject, path, savedAt: now, fields } : null;
}

export function clearDraft(storage: Storage | null | undefined): void {
  try {
    storage?.removeItem(STORAGE_KEY);
  } catch {
    // Storage denied; nothing to remove.
  }
}

export function saveDraft(
  storage: Storage | null | undefined,
  draft: SavedDraft | null,
): void {
  if (!draft || draft.fields.length === 0) {
    clearDraft(storage);
    return;
  }
  try {
    storage?.setItem(STORAGE_KEY, JSON.stringify(draft));
  } catch {
    // Storage denied or full; never break idle hide.
  }
}

function parseDraft(raw: string): SavedDraft | null {
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") return null;
    const obj = parsed as Record<string, unknown>;
    if (
      typeof obj.subject !== "string" ||
      !obj.subject ||
      typeof obj.path !== "string" ||
      typeof obj.savedAt !== "number" ||
      !Number.isFinite(obj.savedAt) ||
      !Array.isArray(obj.fields)
    ) {
      return null;
    }
    const fields: SavedField[] = [];
    for (const item of obj.fields) {
      if (!item || typeof item !== "object") return null;
      const f = item as Record<string, unknown>;
      if (typeof f.key !== "string") return null;
      if (f.kind === "check" && typeof f.value === "boolean") {
        fields.push({ key: f.key, kind: "check", value: f.value });
      } else if (f.kind === "value" && typeof f.value === "string") {
        fields.push({ key: f.key, kind: "value", value: f.value });
      } else {
        return null;
      }
    }
    return {
      subject: obj.subject,
      path: obj.path,
      savedAt: obj.savedAt,
      fields,
    };
  } catch {
    return null;
  }
}

/**
 * Take the saved draft only for the exact `subject` and `path`, within the TTL.
 *
 * - Missing/corrupt or expired -> cleared, returns `null`.
 * - Not signed in (`!subject`) -> returns `null` (kept only until TTL so the same person can sign back in).
 * - Different `subject` -> **immediately cleared**, returns `null` (nobody else ever gets the typing).
 * - Same `subject` on a different `path` -> cleared, returns `null` (never put onto another patient's page).
 * - Same `subject` and `path` -> cleared (one-shot) and returned.
 */
export function takeDraft(
  storage: Storage | null | undefined,
  subject: string | null | undefined,
  path: string,
  now = Date.now(),
): SavedDraft | null {
  let raw: string | null;
  try {
    raw = storage?.getItem(STORAGE_KEY) ?? null;
  } catch {
    return null;
  }
  if (!raw) return null;
  const draft = parseDraft(raw);
  if (
    !draft ||
    now - draft.savedAt > DRAFT_TTL_MS ||
    now < draft.savedAt - 60_000
  ) {
    clearDraft(storage);
    return null;
  }
  if (!subject) return null;
  // Once anyone is signed in, the draft is either restored for the exact same person on the exact same page,
  // or immediately discarded so nobody else (and no other patient page) ever sees it.
  clearDraft(storage);
  if (draft.subject !== subject || draft.path !== path) return null;
  return draft;
}

/**
 * Put saved field values back into `root`, returning the keys still waiting for async-loaded DOM.
 * Dispatches `input` and `change` so Svelte bindings update.
 */
export function applyDraft(
  root: HTMLElement,
  fields: readonly SavedField[],
): SavedField[] {
  const remaining: SavedField[] = [];
  for (const item of fields) {
    const el = findField(root, item.key);
    if (!el || isSensitive(el)) {
      remaining.push(item);
      continue;
    }
    if (item.kind === "check" && isCheck(el)) {
      el.checked = Boolean(item.value);
      el.dispatchEvent(new Event("input", { bubbles: true }));
      el.dispatchEvent(new Event("change", { bubbles: true }));
    } else if (item.kind === "value" && !isCheck(el)) {
      el.value = String(item.value);
      el.dispatchEvent(new Event("input", { bubbles: true }));
      el.dispatchEvent(new Event("change", { bubbles: true }));
    }
  }
  return remaining;
}

/**
 * Restore `draft` into `root`, watching up to `waitMs` for async-mounted form sections to appear.
 * Returns a cleanup function that stops watching immediately.
 */
export function restoreDraft(
  root: HTMLElement,
  draft: SavedDraft,
  waitMs = 5_000,
): () => void {
  let pending = applyDraft(root, draft.fields);
  if (pending.length === 0 || typeof MutationObserver === "undefined") {
    return () => {};
  }
  let stopped = false;
  const observer = new MutationObserver(() => {
    if (stopped) return;
    pending = applyDraft(root, pending);
    if (pending.length === 0) stop();
  });
  const timer = setTimeout(() => stop(), waitMs);
  const stop = () => {
    if (stopped) return;
    stopped = true;
    clearTimeout(timer);
    observer.disconnect();
  };
  observer.observe(root, { childList: true, subtree: true });
  return stop;
}

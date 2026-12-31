// Unsaved form typing held across an idle sign-out (AD-51, H-025, H-115).
//
// When the idle limit hits on a signed-in page, the page is still hidden so an unattended screen shows no PHI,
// and any fields the user changed are kept in tab-only `sessionStorage` bound to their immutable subject and
// exact URL path for at most 30 minutes. When the same person signs back in on that page, what can be put back
// is put back, and the page lists what cannot (a form that is closed again, an option that is not offered, a
// field with nothing to find it by). Nothing is dropped without a word: the stored copy is deleted only when
// everything is back or the person dismisses the list, or if anyone else signs in, signs out, moves to another
// page, or closes the tab. Password and file inputs are never captured.
import type { Field } from "./typed.js";

/** `sessionStorage` key; listed in `src/lib/privacy.ts` and checked by `tests/unit/privacy.test.ts`. */
export const STORAGE_KEY = "ehr.draft";

/** How long a draft may wait for the same person to sign back in (30 minutes). */
export const DRAFT_TTL_MS = 30 * 60 * 1000;

export interface SavedField {
  /** How to find the field again; empty when there is nothing to find it by. */
  key: string;
  kind: "check" | "value";
  value: string | boolean;
  /** What the page called the field, to list it by. */
  label: string;
  /** The words of a chosen option, where `value` is only its code. */
  text?: string;
  /** Never put back, only listed: it was not put back the first time, or cannot be found. */
  listed?: boolean;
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

/**
 * A stable key for a field inside `root`: its `id` when no other element has it, else tag + `name` + index.
 * Empty when there is neither.
 */
function fieldKey(root: HTMLElement, f: Field): string {
  if (f.id && root.querySelectorAll(`[id="${CSS.escape(f.id)}"]`).length < 2)
    return `id:${f.id}`;
  if (!f.name) return "";
  const tag = f.tagName.toLowerCase();
  const same = [
    ...root.querySelectorAll<Field>(`${tag}[name="${CSS.escape(f.name)}"]`),
  ];
  const idx = same.indexOf(f);
  return idx >= 0 ? `name:${tag}:${f.name}:${idx}` : "";
}

function findElement(root: HTMLElement, key: string): Field | null {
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

/** Only a form field: a note that has taken a field's id cannot take its value. */
function findField(root: HTMLElement, key: string): Field | null {
  const el = findElement(root, key);
  return el instanceof HTMLInputElement ||
    el instanceof HTMLSelectElement ||
    el instanceof HTMLTextAreaElement
    ? el
    : null;
}

/** The words of an element without those of the controls inside it. */
function words(el: Element | null | undefined): string {
  if (!el) return "";
  const copy = el.cloneNode(true) as Element;
  copy
    .querySelectorAll("input, select, textarea, button")
    .forEach((c) => c.remove());
  return (copy.textContent ?? "").replace(/\s+/g, " ").trim();
}

/** What the page calls a field: its group's legend, then its label. */
function labelOf(f: Field): string {
  const own = words(f.labels?.[0]) || f.getAttribute("aria-label") || "";
  const group = words(f.closest("fieldset")?.querySelector(":scope > legend"));
  return [group, own || f.name || f.id]
    .filter(Boolean)
    .join(": ")
    .slice(0, 200);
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
  for (const f of new Set(modified)) {
    if (!f.isConnected || isSensitive(f)) continue;
    // A radio that is not chosen says nothing: the chosen one of its group says it all.
    if (f instanceof HTMLInputElement && f.type === "radio" && !f.checked)
      continue;
    const key = fieldKey(root, f);
    const item: SavedField = isCheck(f)
      ? { key, kind: "check", value: f.checked, label: labelOf(f) }
      : { key, kind: "value", value: f.value, label: labelOf(f) };
    if (f instanceof HTMLSelectElement && f.selectedOptions[0])
      item.text = words(f.selectedOptions[0]);
    if (!key) item.listed = true;
    fields.push(item);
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
      const rest = {
        key: f.key,
        label: typeof f.label === "string" ? f.label : "",
        ...(typeof f.text === "string" ? { text: f.text } : {}),
        ...(f.listed === true ? { listed: true } : {}),
      };
      if (f.kind === "check" && typeof f.value === "boolean") {
        fields.push({ ...rest, kind: "check", value: f.value });
      } else if (f.kind === "value" && typeof f.value === "string") {
        fields.push({ ...rest, kind: "value", value: f.value });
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

/** The stored draft, if it is whole and in date; anything else is deleted. */
function stored(
  storage: Storage | null | undefined,
  now: number,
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
  return draft;
}

/**
 * The saved draft, only for the exact `subject` and `path`, within the TTL.
 *
 * - Missing/corrupt or expired -> cleared, returns `null`.
 * - Not signed in (`!subject`) -> returns `null` (kept only until TTL so the same person can sign back in).
 * - Different `subject` -> **immediately cleared**, returns `null` (nobody else ever gets the typing).
 * - Same `subject` on a different `path` -> cleared, returns `null` (never put onto another patient's page).
 * - Same `subject` and `path` -> returned, and kept until {@link keepDraft} says what is left of it.
 */
export function readDraft(
  storage: Storage | null | undefined,
  subject: string | null | undefined,
  path: string,
  now = Date.now(),
): SavedDraft | null {
  const draft = stored(storage, now);
  if (!draft || !subject) return null;
  if (draft.subject !== subject || draft.path !== path) {
    clearDraft(storage);
    return null;
  }
  return draft;
}

/** After a restore: keep what was not put back, to be listed, and delete the rest. */
export function keepDraft(
  storage: Storage | null | undefined,
  draft: SavedDraft,
  left: SavedField[],
): void {
  saveDraft(storage, { ...draft, fields: left });
}

/** The page is about to hide again: add to the new draft what the stored one still owes. */
export function mergeDraft(
  storage: Storage | null | undefined,
  fresh: SavedDraft | null,
  subject: string,
  path: string,
  now = Date.now(),
): SavedDraft | null {
  const old = stored(storage, now);
  if (!old || old.subject !== subject || old.path !== path) return fresh;
  if (!fresh) return old;
  const owed = old.fields.filter(
    (o) =>
      !fresh.fields.some(
        (f) => f.key === o.key && (!o.listed || f.value === o.value),
      ),
  );
  return { ...fresh, fields: [...fresh.fields, ...owed] };
}

/**
 * Put saved field values back into `root`, returning those not put back: the field is not there, the option is not
 * offered, or the field would not take the value. Dispatches `input` and `change` so Svelte bindings update. An
 * unchosen radio is left alone: Svelte reads any `change` on a radio as choosing it.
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
      if (el.type === "radio" && !item.value) continue;
      el.checked = Boolean(item.value);
    } else if (item.kind === "value" && !isCheck(el)) {
      const value = String(item.value);
      if (
        el instanceof HTMLSelectElement &&
        ![...el.options].some((o) => o.value === value)
      ) {
        remaining.push(item);
        continue;
      }
      el.value = value;
      if (el.value !== value) {
        remaining.push(item);
        continue;
      }
    } else {
      remaining.push(item);
      continue;
    }
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
  }
  return remaining;
}

/** Whether the field still holds what was put into it. */
function holds(root: HTMLElement, item: SavedField): boolean {
  const el = findField(root, item.key);
  if (!el) return false;
  if (item.kind === "value") return el.value === item.value;
  return (
    isCheck(el) &&
    (el.checked === item.value || (el.type === "radio" && !item.value))
  );
}

/**
 * Restore `draft` into `root`, watching up to `waitMs` for fields that arrive later. It stops sooner when the person
 * presses or clicks anything: from then on a form that appears may be about something else. `done` is told, once, what
 * is not on the page as it was saved. Returns a cleanup that stops without telling.
 */
export function restoreDraft(
  root: HTMLElement,
  draft: SavedDraft,
  done: (left: SavedField[]) => void = () => {},
  waitMs = 5_000,
): () => void {
  const listed = draft.fields.filter((f) => f.listed);
  const wanted = draft.fields.filter((f) => !f.listed);
  let pending = applyDraft(root, wanted);
  let stopped = false;
  const observer = new MutationObserver(() => {
    if (!stopped && pending.length > 0) pending = applyDraft(root, pending);
  });
  const stop = () => {
    stopped = true;
    clearTimeout(timer);
    observer.disconnect();
    root.ownerDocument.removeEventListener("pointerdown", finish, true);
    root.ownerDocument.removeEventListener("keydown", finish, true);
  };
  const finish = () => {
    if (stopped) return;
    stop();
    const missing = wanted.filter(
      (f) => pending.includes(f) || !holds(root, f),
    );
    done([...missing, ...listed].map((f) => ({ ...f, listed: true })));
  };
  const timer = setTimeout(finish, waitMs);
  observer.observe(root, { childList: true, subtree: true });
  root.ownerDocument.addEventListener("pointerdown", finish, true);
  root.ownerDocument.addEventListener("keydown", finish, true);
  return stop;
}

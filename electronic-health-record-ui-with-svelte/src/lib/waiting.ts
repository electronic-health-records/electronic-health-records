// VC-4: an answer that is taking a long time is said, so that a page still waiting is not read as a page with nothing on it
// (H-102). `api.ts` marks every request; the layout shows the notice.
//
// A store and not `$state`: the browser tests load modules that reach `api.ts` without the Svelte compiler.

import { writable } from "svelte/store";

/** How long a request may go unanswered before the page says so. */
export const SLOW_AFTER_MS = 5_000;

let late = 0;
/** Some request has waited longer than `SLOW_AFTER_MS` and still has no answer. */
export const slow = writable(false);

const count = (by: number) => {
  late += by;
  slow.set(late > 0);
};

/** Run `work`, a request and the reading of its answer, counting it as late while it has gone on too long. */
export async function during<T>(work: () => Promise<T>): Promise<T> {
  let counted = false;
  const timer = setTimeout(() => {
    counted = true;
    count(1);
  }, SLOW_AFTER_MS);
  try {
    return await work();
  } finally {
    clearTimeout(timer);
    if (counted) count(-1);
  }
}

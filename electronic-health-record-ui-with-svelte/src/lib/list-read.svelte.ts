// When a list across patients was read, and whether to keep it when it is read again (EC-12, H-016). A worklist is not read
// again by itself, since each read is audited, so it says its age (`DataAge.svelte`). A reading that gets no answer
// leaves the list on screen and says it may be old: an empty page could be read as nothing to do.
import { SvelteDate, SvelteMap } from "svelte/reactivity";
import { noAnswer } from "./data-age.js";

/**
 * The parts of an open page that are read again by themselves (AD-3, H-016): the allergies, the refusals, a need. A part
 * whose reading gets no answer stays as it is on screen, with the form being typed into it, and the page says it may be
 * old. An answer that a part may not be shown takes it away.
 */
export class PartReads {
  // When each part that is on screen was read, and the parts among them that were kept for want of an answer.
  #at = new SvelteMap<string, number>();
  #kept = new SvelteMap<string, number>();

  /** What to show after `answer`, the reading of `part` in the background, came to replace `shown`. */
  again<T extends { status: number }>(
    part: string,
    shown: T | null | undefined,
    answer: T,
  ): T {
    if (!shown || noAnswer(shown.status) || !noAnswer(answer.status))
      return this.first(part, answer);
    this.#kept.set(part, this.#at.get(part) ?? Date.now());
    return shown;
  }

  /** What to show after a reading somebody asked for: the answer, whatever it is. */
  first<T extends { status: number }>(part: string, answer: T): T {
    this.#kept.delete(part);
    this.#at.set(part, Date.now());
    return answer;
  }

  /** Nothing is on screen any more. */
  forget(): void {
    this.#kept.clear();
    this.#at.clear();
  }

  /** Only these parts are on screen now: one that has gone, with its record say, warns of nothing. */
  only(shown: string[]): void {
    for (const part of [...this.#at.keys(), ...this.#kept.keys()])
      if (!shown.includes(part)) {
        this.#at.delete(part);
        this.#kept.delete(part);
      }
  }

  /** Whether something on screen could not be read again. */
  get failed(): boolean {
    return this.#kept.size > 0;
  }

  /** When the page as a whole was read: `page`, or the oldest part kept when that is earlier. */
  since(page: Date | null): Date | null {
    if (!page) return null;
    const oldest = Math.min(...this.#kept.values());
    return oldest < page.getTime() ? new SvelteDate(oldest) : page;
  }
}

export class ListRead {
  /** When what is shown was read; null when nothing is shown. */
  at = $state<Date | null>(null);
  /** The last try to read it again got no answer. */
  failed = $state(false);

  /**
   * Told of every answer, and whether a list is shown that this reading was to replace. True when that list stays: the
   * page then changes nothing. An answer that the list may not be shown takes it away.
   */
  keeps(status: number, shown: boolean): boolean {
    if (shown && this.at && noAnswer(status)) {
      this.failed = true;
      return true;
    }
    this.failed = false;
    this.at = status === 200 ? new SvelteDate() : null;
    return false;
  }
}

import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Comparison from "../../src/routes/patients/compare/+page.svelte";
import { STRINGS } from "../../src/lib/strings";

vi.mock("$app/state", () => ({ page: { data: { locale: "en-001" } } }));

const result = (decision = "review") =>
  Response.json({
    score: 0.6,
    decision,
    fields: [],
    deterministic: null,
    conflicts: [],
  });
const compare = () =>
  screen.getByRole<HTMLButtonElement>("button", { name: STRINGS.compare });
const edit = (name: string) =>
  fireEvent.input(screen.getAllByLabelText(STRINGS.given)[1]!, {
    target: { value: name },
  });
function start() {
  const fetcher = vi.fn(async () => result());
  vi.stubGlobal("fetch", fetcher);
  render(Comparison);
  return fetcher;
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe("only the submitted pair may have a comparison (H-001)", () => {
  it("removes the previous answer while comparing the same inputs again", async () => {
    const fetcher = start();
    await fireEvent.click(compare());
    await screen.findByRole("table");
    const pending = Promise.withResolvers<Response>();
    fetcher.mockReturnValueOnce(pending.promise);
    await fireEvent.click(compare());
    expect(compare().disabled).toBe(true);
    expect(screen.queryByRole("table")).toBeNull();
    pending.resolve(result());
    await screen.findByRole("table");
  });

  it.each([403, 500])(
    "clears a %s warning on a birth date edit without submitting",
    async (status) => {
      const fetcher = start();
      fetcher.mockResolvedValueOnce(new Response(null, { status }));
      await fireEvent.click(compare());
      await screen.findByRole("alert");
      await fireEvent.input(screen.getAllByLabelText(STRINGS.birthDate)[0]!, {
        target: { value: "1980-03-14" },
      });
      expect(screen.queryByRole("alert")).toBeNull();
      expect(fetcher).toHaveBeenCalledTimes(1);
    },
  );

  it.each([200, 403, 500])(
    "ignores a late %s after editing away and back",
    async (status) => {
      const fetcher = start();
      const pending = Promise.withResolvers<Response>();
      fetcher.mockReturnValueOnce(pending.promise);
      await edit("Ann");
      await fireEvent.click(compare());
      await edit("Bob");
      await edit("Ann");
      expect(compare().disabled).toBe(false);
      await fireEvent.click(compare());
      const answer = await screen.findByRole("heading", { level: 2 });
      expect(answer.textContent).toContain(STRINGS.decisions.review);
      pending.resolve(
        status === 200 ? result("non_match") : new Response(null, { status }),
      );
      await new Promise((resolve) => setTimeout(resolve, 0));
      expect(screen.getByRole("heading", { level: 2 }).textContent).toContain(
        STRINGS.decisions.review,
      );
      expect(screen.queryByRole("alert")).toBeNull();
      expect(fetcher).toHaveBeenCalledTimes(2);
    },
  );
});

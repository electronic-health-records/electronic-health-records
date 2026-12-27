import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Search from "../../src/routes/patients/+page.svelte";
import { STRINGS } from "../../src/lib/strings";

vi.mock("$app/state", () => ({ page: { data: { locale: "en-001" } } }));

const firstPage = () =>
  Response.json(
    {
      results: [
        {
          id: "p1",
          version: 1,
          author: "synthetic",
          patient: {
            names: [{ family: "Smith", given: ["Ann"] }],
            identifiers: [],
            addresses: [],
            telecom: [],
          },
        },
      ],
    },
    { headers: { link: '</api/patients?family=Smi&cursor=c1>; rel="next"' } },
  );
const search = () =>
  screen.getByRole<HTMLButtonElement>("button", { name: STRINGS.search });
const more = () => screen.findByRole("button", { name: STRINGS.searchMore });
const edit = (label: string, value: string) =>
  fireEvent.input(screen.getByLabelText(label), { target: { value } });

async function openSearch() {
  const fetcher = vi.fn(async () => firstPage());
  vi.stubGlobal("fetch", fetcher);
  render(Search);
  await edit(STRINGS.family, "Smi");
  return fetcher;
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe("only the current patient search may answer (H-002)", () => {
  it("removes rows, paging and the failed-page warning on an edit without searching", async () => {
    const fetcher = await openSearch();
    await fireEvent.click(search());
    fetcher.mockResolvedValueOnce(new Response(null, { status: 500 }));
    await fireEvent.click(await more());
    await screen.findByRole("alert");
    screen.getByRole("link", { name: /Smith, Ann/ });
    await edit(STRINGS.nationalNumber, "9434765919");
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.queryByRole("link", { name: /Smith, Ann/ })).toBeNull();
    expect(
      screen.queryByRole("button", { name: STRINGS.searchMore }),
    ).toBeNull();
    expect(fetcher).toHaveBeenCalledTimes(2);
  });

  it("clears a withheld-match notice when the birth date changes", async () => {
    const fetcher = await openSearch();
    fetcher.mockResolvedValueOnce(
      Response.json({ results: [], not_viewable: true }),
    );
    await fireEvent.click(search());
    await screen.findByText(STRINGS.searchLeftOut);
    await edit(STRINGS.birthDate, "1980-03-14");
    expect(screen.queryByText(STRINGS.searchLeftOut)).toBeNull();
    expect(screen.queryByText(STRINGS.noResults)).toBeNull();
  });

  it("keeps the new search busy when the older one finishes first", async () => {
    const fetcher = await openSearch();
    const old = Promise.withResolvers<Response>();
    const current = Promise.withResolvers<Response>();
    fetcher
      .mockReturnValueOnce(old.promise)
      .mockReturnValueOnce(current.promise);
    await fireEvent.click(search());
    await edit(STRINGS.family, "Other");
    await fireEvent.click(search());
    expect(fetcher).toHaveBeenCalledTimes(2);
    old.resolve(firstPage());
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(search().disabled).toBe(true);
    expect(screen.queryByRole("table")).toBeNull();
    current.resolve(Response.json({ results: [] }));
    await screen.findByText(STRINGS.noResults);
  });

  it.each(["search", "more", "failure"])(
    "ignores a late %s after editing away and back",
    async (kind) => {
      const fetcher = await openSearch();
      const pending = Promise.withResolvers<Response>();
      if (kind === "more") await fireEvent.click(search());
      fetcher.mockReturnValueOnce(pending.promise);
      await fireEvent.click(kind === "more" ? await more() : search());
      expect(search().disabled).toBe(true);
      await edit(STRINGS.family, "Other");
      await edit(STRINGS.family, "Smi");
      expect(search().disabled).toBe(false);
      fetcher.mockResolvedValueOnce(Response.json({ results: [] }));
      await fireEvent.click(search());
      await screen.findByText(STRINGS.noResults);

      pending.resolve(
        kind === "failure" ? new Response(null, { status: 500 }) : firstPage(),
      );
      await new Promise((resolve) => setTimeout(resolve, 0));
      screen.getByText(STRINGS.noResults);
      expect(screen.queryByRole("alert")).toBeNull();
      expect(screen.queryByRole("table")).toBeNull();
      expect(
        screen.queryByRole("button", { name: STRINGS.searchMore }),
      ).toBeNull();
    },
  );
});

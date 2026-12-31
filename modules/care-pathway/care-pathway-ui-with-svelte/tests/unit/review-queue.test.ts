// Unit tests for the duplicate review-queue repository methods (T-10):
// that `listReviewQueue`/`decideReview` hit the right endpoint/verb with
// the right query params and body encoding. Uses an injected fake fetch
// (no network).
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, waitFor } from "@testing-library/svelte";
import { tick } from "svelte";
import ReviewQueue from "../../src/routes/review-queue/+page.svelte";
import { ApiClient } from "../../src/lib/api/client";
import { CarePathwayRepository } from "../../src/lib/api/care-pathways";
import type { ReviewQueueItem } from "../../src/lib/api/types";

function mockFetch(
  impl: (input: RequestInfo | URL, init?: RequestInit) => Promise<Response>,
) {
  return impl as unknown as typeof fetch;
}

function jsonResponse(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json" },
  });
}

const sampleItem: ReviewQueueItem = {
  id: "r1",
  pathway_id_a: "a1",
  pathway_id_b: "a2",
  match_score: 0.82,
  match_quality: "high",
  detection_method: "import_duplicate_detection",
  score_breakdown: undefined,
  status: "pending",
  provenance: "import",
  reviewed_by: null,
  created_at: "2026-09-13T00:00:00Z",
  reviewed_at: null,
};

describe("CarePathwayRepository review-queue methods", () => {
  // Pins: an omitted filter/limit sends no corresponding query param,
  // and a supplied one is passed through as-is.
  it("GETs the review-queue list with only the supplied filters", async () => {
    const urls: string[] = [];
    const client = new ApiClient({
      baseUrl: "http://test",
      fetch: mockFetch(async (input) => {
        urls.push(String(input));
        return jsonResponse({ items: [sampleItem], total: 1 });
      }),
    });
    const repo = new CarePathwayRepository(client);
    const result = await repo.listReviewQueue({
      status: "pending",
      limit: 25,
    });
    await repo.listReviewQueue();
    expect(urls[0]).toContain("/api/care-pathways/review-queue?");
    expect(urls[0]).toContain("status=pending");
    expect(urls[0]).toContain("limit=25");
    expect(urls[1]).toBe("http://test/api/care-pathways/review-queue");
    expect(result.items).toHaveLength(1);
    expect(result.total).toBe(1);
  });

  // Pins: the decision is a JSON POST to the item-scoped path, body
  // `{status}` only.
  it("POSTs a decision to the item-scoped path", async () => {
    let capturedUrl = "";
    let capturedBody = "";
    let capturedMethod = "";
    const client = new ApiClient({
      baseUrl: "http://test",
      fetch: mockFetch(async (input, init) => {
        capturedUrl = String(input);
        capturedMethod = init?.method ?? "";
        capturedBody = init?.body as string;
        return jsonResponse({ ...sampleItem, status: "confirmed" });
      }),
    });
    const repo = new CarePathwayRepository(client);
    const result = await repo.decideReview("r1", "confirmed");
    expect(capturedUrl).toBe(
      "http://test/api/care-pathways/review-queue/r1/decision",
    );
    expect(capturedMethod).toBe("POST");
    expect(JSON.parse(capturedBody)).toEqual({ status: "confirmed" });
    expect(result.status).toBe("confirmed");
  });

  // Pins: an already-decided item surfaces its 422 as a catchable
  // ApiError, not a crash.
  it("surfaces a 422 decision conflict as an ApiError", async () => {
    const client = new ApiClient({
      baseUrl: "http://test",
      fetch: mockFetch(async () =>
        jsonResponse({ error: "unprocessable_entity" }, 422),
      ),
    });
    const repo = new CarePathwayRepository(client);
    await expect(repo.decideReview("r1", "rejected")).rejects.toMatchObject({
      status: 422,
    });
  });
});

const path = "/api/care-pathways/review-queue";
const continuation = `${path}?status=undecided&cursor=opaque_2`;
const later = {
  ...sampleItem,
  id: "r2",
  pathway_id_a: "b1",
  pathway_id_b: "b2",
};

function pageOf(items: ReviewQueueItem[], next?: string) {
  const response = jsonResponse({ items, total: items.length });
  if (next) response.headers.set("link", `<${next}>; rel="next"`);
  return response;
}

describe("review queue paging", () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it("keeps only next links for this queue", async () => {
    for (const url of [
      "https://other.example/queue",
      "/api/care-pathways?cursor=1",
    ]) {
      const repo = CarePathwayRepository.withFetch(
        mockFetch(async () => pageOf([], url)),
      );
      expect((await repo.listReviewQueue()).next).toBeNull();
    }
  });

  it("keeps the first page on a failed continuation, then appends each pair once", async () => {
    const fetch = vi
      .fn()
      .mockResolvedValueOnce(pageOf([sampleItem], continuation))
      .mockResolvedValueOnce(jsonResponse({ detail: "Try again" }, 503))
      .mockResolvedValueOnce(pageOf([sampleItem, later]));
    vi.stubGlobal("fetch", fetch);
    const view = render(ReviewQueue);
    const more = await view.findByRole("button", { name: "Load more" });
    await fireEvent.click(more);
    expect((await view.findByRole("alert")).textContent).toBe("Try again");
    expect(view.getByText("a1")).toBeTruthy();
    await fireEvent.click(more);
    expect(await view.findByText("b1")).toBeTruthy();
    expect(view.getAllByText("a1")).toHaveLength(1);
    expect(view.queryByRole("alert")).toBeNull();
    expect(view.queryByText("Load more")).toBeNull();
    expect(fetch.mock.calls.map(([url]) => new URL(url).search)).toEqual([
      "?status=undecided",
      "?status=undecided&cursor=opaque_2",
      "?status=undecided&cursor=opaque_2",
    ]);
  });

  it("clears the old page when access is refused instead of claiming an empty result", async () => {
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValueOnce(pageOf([sampleItem], continuation))
        .mockResolvedValueOnce(jsonResponse({ detail: "Sign in again" }, 401)),
    );
    const view = render(ReviewQueue);
    await fireEvent.click(await view.findByText("Load more"));
    expect((await view.findByRole("alert")).textContent).toBe("Sign in again");
    expect(view.queryByText("a1")).toBeNull();
    expect(view.queryByText("Load more")).toBeNull();
    expect(
      view.queryByText("No candidate pairs match this filter."),
    ).toBeNull();
  });

  it("withholds just the unavailable pair after a decision returns 404", async () => {
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValueOnce(
          pageOf([sampleItem, { ...later, match_score: 0.74 }], continuation),
        )
        .mockResolvedValueOnce(jsonResponse({ detail: "Unavailable a1" }, 404)),
    );
    const view = render(ReviewQueue);
    const buttons = await view.findAllByText("Reject");
    await fireEvent.click(buttons[0]!);
    expect((await view.findByRole("alert")).textContent).toBe("Not found");
    expect(view.queryByText("a1")).toBeNull();
    expect(view.queryByText("a2")).toBeNull();
    expect(view.queryByText("82% (high)")).toBeNull();
    expect(view.getByText("b1")).toBeTruthy();
    expect(view.getByText("74% (high)")).toBeTruthy();
    expect(view.getAllByText("Reject")).toHaveLength(1);
    expect(view.getByText("Load more")).toBeTruthy();
  });

  it("ignores a late continuation when the filter changes", async () => {
    const pending =
      Promise.withResolvers<
        Awaited<ReturnType<CarePathwayRepository["listReviewQueue"]>>
      >();
    const list = vi
      .spyOn(CarePathwayRepository.prototype, "listReviewQueue")
      .mockResolvedValueOnce({
        items: [sampleItem],
        total: 1,
        next: continuation,
      })
      .mockReturnValueOnce(pending.promise)
      .mockResolvedValueOnce({
        items: [{ ...later, status: "confirmed" }],
        total: 1,
        next: null,
      });
    const view = render(ReviewQueue);
    const more = await view.findByText("Load more");
    await fireEvent.click(more);
    await fireEvent.click(more);
    expect(list).toHaveBeenCalledTimes(2);
    await fireEvent.change(view.getByLabelText("Status"), {
      target: { value: "confirmed" },
    });
    expect(await view.findByText("b1")).toBeTruthy();
    expect(list).toHaveBeenLastCalledWith({ status: "confirmed" }, undefined);
    pending.resolve({ items: [sampleItem], total: 1, next: continuation });
    await pending.promise;
    await tick();
    expect(view.queryByText("a1")).toBeNull();
    expect(view.queryByText("Load more")).toBeNull();
    expect(view.getByText("b1")).toBeTruthy();
  });

  it("lists a pair advised for merging by default, as work still to do", async () => {
    const advised = { ...sampleItem, status: "automerged" as const };
    const fetch = vi
      .fn()
      .mockResolvedValueOnce(pageOf([advised]))
      .mockResolvedValueOnce(
        jsonResponse({ ...advised, status: "rejected" as const }),
      );
    vi.stubGlobal("fetch", fetch);
    const view = render(ReviewQueue);
    const reject = await view.findByText("Reject");
    expect(new URL(fetch.mock.calls[0]![0]).search).toBe("?status=undecided");
    expect(view.getByText("Confirm duplicate")).toBeTruthy();
    const table = view.getByRole("table").textContent;
    expect(table).toContain("Merge advised, not merged");
    expect(table).not.toContain("Auto-merged");
    await fireEvent.click(reject);
    // Decided, so it is no longer work.
    await waitFor(() => expect(view.queryByText("a1")).toBeNull());
  });

  it("waits for overlapping decisions before restarting the undecided page once", async () => {
    const hold = Promise.withResolvers<Response>();
    const fetch = vi
      .fn()
      .mockResolvedValueOnce(pageOf([sampleItem, later], continuation))
      .mockReturnValueOnce(hold.promise)
      .mockResolvedValueOnce(jsonResponse({ ...later, status: "confirmed" }))
      .mockResolvedValueOnce(pageOf([]));
    vi.stubGlobal("fetch", fetch);
    const view = render(ReviewQueue);
    const [first, second] = await view.findAllByText("Confirm duplicate");
    await fireEvent.click(first!);
    await fireEvent.click(second!);
    await waitFor(() => expect(view.queryByText("b1")).toBeNull());
    expect(fetch).toHaveBeenCalledTimes(3);
    hold.resolve(jsonResponse({ ...sampleItem, status: "confirmed" }));
    expect(
      await view.findByText("No candidate pairs match this filter."),
    ).toBeTruthy();
    expect(fetch).toHaveBeenCalledTimes(4);
    expect(new URL(fetch.mock.calls[3]![0]).search).toBe("?status=undecided");
  });
});

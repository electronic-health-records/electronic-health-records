<!--
  Duplicate review queue (/review-queue, T-10) — the stored candidate
  pairs from imports and batch scans, with per-row decisions.

  Deliberately does **not** trigger a merge: "confirmed" only marks the
  pair ready-for-merge (matching the service's own scope); the operator
  still performs the actual merge from either pathway's own detail page
  (`/[pid]`'s existing "Merge into this record" action), which needs to
  pick which side survives — a decision this list has no basis to make
  for them.

  State:
    - items / loading / error — the fetched queue for the current filter.
    - statusFilter — re-queries the server on change (the endpoint
      filters server-side).
    - deciding — per-item-id submitting flag, so one row's action does
      not disable the whole table.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { CarePathwayRepository } from "#lib/api/care-pathways.js";
  import { ApiError } from "#lib/api/client.js";
  import { t } from "#lib/i18n.svelte.js";
  import type { ReviewQueueItem, ReviewQueueFilter } from "#lib/api/types.js";

  const repo = CarePathwayRepository.withFetch();

  type ReviewRow = ReviewQueueItem | { id: string; unavailable: true };
  let items = $state<ReviewRow[]>([]);
  let loading = $state(true);
  let next = $state<string | null>(null);
  let table = $state<HTMLTableElement>();
  let latestRead = 0;
  let error = $state<string | null>(null);
  let statusFilter = $state<ReviewQueueFilter | "">("undecided");

  /** Per-item decision state: submitting flag + any inline error. */
  let deciding = $state<Record<string, boolean>>({});
  let decideErrors = $state<Record<string, string>>({});

  const saving = $derived(Object.values(deciding).some(Boolean));
  let restartPending = false;

  onMount(load);

  function describe(err: unknown): string {
    return err instanceof Error ? err.message : String(err);
  }

  /**
   * Still waiting for a verdict. `automerged` is advice to merge: nothing has
   * merged the pair, so a person decides it like a pending one.
   */
  function undecided(status: string): boolean {
    return status === "pending" || status === "automerged";
  }

  /** Whether a row still belongs in the list the filter asked for. */
  function matchesFilter(status: string): boolean {
    if (!statusFilter) return true;
    return statusFilter === "undecided"
      ? undecided(status)
      : status === statusFilter;
  }

  /** Translated label for a wire status token; unknown tokens pass through. */
  function statusLabel(status: string): string {
    switch (status) {
      case "pending":
        return t("reviewQueue.status.pending");
      case "confirmed":
        return t("reviewQueue.status.confirmed");
      case "rejected":
        return t("reviewQueue.status.rejected");
      case "automerged":
        return t("reviewQueue.status.automerged");
      default:
        return status;
    }
  }

  function load() {
    items = [];
    next = null;
    decideErrors = {};
    void readPage();
  }

  async function readPage(trigger?: HTMLButtonElement) {
    const request = ++latestRead;
    loading = true;
    error = null;
    try {
      const page = await repo.listReviewQueue(
        { status: statusFilter || undefined },
        next ?? undefined,
      );
      // A new filter or refresh can finish ahead of the previous read.
      if (request !== latestRead) return;
      const firstNew = items.length;
      // Inserts between offset-based pages can repeat a pair.
      // A later read of the same pair replaces the earlier one, in its place.
      const byId = new Map(
        [...items, ...page.items].map((item) => [item.id, item]),
      );
      items = [...byId.values()];
      next = page.next;
      if (
        trigger &&
        document.activeElement === trigger &&
        items.length > firstNew
      ) {
        await tick();
        if (request === latestRead) {
          table?.tBodies[0]?.rows[firstNew]?.querySelector("a")?.focus();
        }
      }
    } catch (err) {
      if (request !== latestRead) return;
      if (
        err instanceof ApiError &&
        (err.isUnauthorized || err.status === 403)
      ) {
        items = [];
        next = null;
      }
      error = describe(err);
    } finally {
      if (request === latestRead) loading = false;
    }
  }

  async function decide(
    item: ReviewQueueItem,
    status: "confirmed" | "rejected",
  ) {
    deciding = { ...deciding, [item.id]: true };
    decideErrors = { ...decideErrors, [item.id]: "" };
    try {
      const decided = await repo.decideReview(item.id, status);
      if (!matchesFilter(decided.status)) {
        items = items.filter((i) => i.id !== item.id);
        // The next signed offset now skips a still-listed row. Restart
        // once, after any other in-flight decisions have settled.
        if (next) restartPending = true;
      } else {
        items = items.map((i) => (i.id === item.id ? decided : i));
      }
    } catch (err) {
      // A 404 can mean that access to one of the pathways was lost.
      // Keep only the row key for the inline notice.
      if (err instanceof ApiError && err.isNotFound) {
        items = items.map((row) =>
          row.id === item.id ? { id: row.id, unavailable: true } : row,
        );
        return;
      }
      const message =
        err instanceof ApiError && err.status === 422
          ? t("reviewQueue.error.alreadyDecided")
          : describe(err);
      decideErrors = { ...decideErrors, [item.id]: message };
    } finally {
      deciding = { ...deciding, [item.id]: false };
      if (!saving && restartPending) {
        restartPending = false;
        load();
      }
    }
  }
</script>

<svelte:head><title>{t("reviewQueue.head.title")}</title></svelte:head>

<header>
  <h1>{t("reviewQueue.title")}</h1>
  <p class="muted">{t("reviewQueue.intro")}</p>
</header>

<section class="surface stack">
  <div class="row">
    <label class="inline">
      {t("reviewQueue.filterStatus")}
      <select bind:value={statusFilter} onchange={load} disabled={saving}>
        <option value="">{t("bulk.jobs.all")}</option>
        <option value="undecided">{t("reviewQueue.status.undecided")}</option>
        <option value="pending">{t("reviewQueue.status.pending")}</option>
        <option value="confirmed">{t("reviewQueue.status.confirmed")}</option>
        <option value="rejected">{t("reviewQueue.status.rejected")}</option>
        <option value="automerged">{t("reviewQueue.status.automerged")}</option>
      </select>
    </label>
    <button type="button" class="button" onclick={load} disabled={saving}>
      {t("bulk.jobs.refresh")}
    </button>
  </div>
  {#if error}<div class="banner error" role="alert">{error}</div>{/if}
  {#if items.length}
    <table class="queue" bind:this={table}>
      <thead>
        <tr>
          <th>{t("reviewQueue.col.pair")}</th>
          <th>{t("reviewQueue.col.score")}</th>
          <th>{t("reviewQueue.col.detection")}</th>
          <th>{t("reviewQueue.col.provenance")}</th>
          <th>{t("reviewQueue.col.status")}</th>
          <th>{t("reviewQueue.col.queuedAt")}</th>
          <th>{t("reviewQueue.col.actions")}</th>
        </tr>
      </thead>
      <tbody>
        {#each items as item (item.id)}
          {#if "unavailable" in item}
            <tr>
              <td colspan="7">
                <span class="banner error small" role="alert">
                  {t("detail.notFound")}
                </span>
              </td>
            </tr>
          {:else}
            <tr>
              <td>
                <a href={`/${item.pathway_id_a}`}>
                  <code>{item.pathway_id_a}</code>
                </a>
                <span aria-hidden="true">↔</span>
                <a href={`/${item.pathway_id_b}`}>
                  <code>{item.pathway_id_b}</code>
                </a>
              </td>
              <td>
                {Math.round(item.match_score * 100)}% ({item.match_quality})
              </td>
              <td>{item.detection_method}</td>
              <td>{item.provenance}</td>
              <td>{statusLabel(item.status)}</td>
              <td>{new Date(item.created_at).toLocaleString()}</td>
              <td>
                {#if undecided(item.status)}
                  <div class="actions">
                    <button
                      type="button"
                      class="button primary"
                      disabled={loading || deciding[item.id]}
                      onclick={() => decide(item, "confirmed")}
                    >
                      {t("reviewQueue.confirm")}
                    </button>
                    <button
                      type="button"
                      class="button"
                      disabled={loading || deciding[item.id]}
                      onclick={() => decide(item, "rejected")}
                    >
                      {t("reviewQueue.reject")}
                    </button>
                  </div>
                  {#if decideErrors[item.id]}
                    <p class="banner error small" role="alert">
                      {decideErrors[item.id]}
                    </p>
                  {/if}
                {:else}
                  <span class="muted small">
                    {item.reviewed_by ?? t("reviewQueue.unknownReviewer")}
                    {#if item.reviewed_at}
                      · {new Date(item.reviewed_at).toLocaleString()}
                    {/if}
                  </span>
                {/if}
              </td>
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
  {/if}
  {#if loading}
    <p class="muted" role="status">{t("bulk.jobs.loading")}</p>
  {:else if !items.length && !next && !error}
    <p class="muted" role="status">{t("reviewQueue.empty")}</p>
  {/if}
  {#if next}
    <div class="row">
      <button
        type="button"
        class="button"
        aria-disabled={loading || saving}
        onclick={(event) => {
          if (!loading && !saving) void readPage(event.currentTarget);
        }}
      >
        {t("list.more")}
      </button>
    </div>
  {/if}
</section>

<style>
  .inline {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.875rem;
  }
  .queue {
    width: 100%;
    border-collapse: collapse;
  }
  .queue th,
  .queue td {
    text-align: start;
    vertical-align: top;
    padding: 0.375rem 0.5rem;
    border-bottom: 1px solid var(--mxi-color-border);
  }
  .queue th {
    font-size: 0.8125rem;
  }
  .queue code {
    overflow-wrap: anywhere;
  }
  .actions {
    display: flex;
    gap: 0.375rem;
  }
  .small {
    font-size: 0.75rem;
  }
</style>

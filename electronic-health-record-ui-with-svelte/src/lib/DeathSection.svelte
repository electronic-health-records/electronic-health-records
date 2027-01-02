<script lang="ts">
  // Report that a patient has died, and act on a report (BV-1, H-046). Any member of staff may report;
  // who may read the reasons and take a step is the service's to decide (OQ-BV2), so a role that may
  // not sees the report form and a sentence saying the rest is not shown. Who acts is the token.
  import { onDestroy } from "svelte";
  import { siteWhenText } from "./access-log.js";
  import { ListRead } from "./list-read.svelte.js";
  import { Busy } from "#lib/busy.svelte.js";
  import { call } from "./api.js";
  import { handle } from "./answers.js";
  import {
    SOURCES,
    assertionLine,
    emptyReport,
    loadAssertions,
    reportBody,
    statusText,
    stepBody,
    stepsFor,
    type Status,
    type StoredAssertion,
  } from "./death.js";
  import { TEXT } from "./i18n.js";
  import { newIdempotencyKey } from "./idempotency.js";
  import Said from "./Said.svelte";
  import WrittenUnseen from "./WrittenUnseen.svelte";

  const busy = new Busy();
  let {
    patientId,
    siteZone = "UTC",
    asserted = false,
    onchange,
  }: {
    patientId: string;
    siteZone?: string;
    asserted?: boolean;
    onchange: () => void | Promise<void>;
  } = $props();

  const reading = new ListRead();
  let pending = $state(false);
  const staleAt = $derived(
    reading.failed && reading.at
      ? siteWhenText(reading.at.toISOString(), siteZone)
      : null,
  );
  let status = $state<number | null>(null);
  // The record exists and cannot be viewed, for legal reasons (OQ-FH2).
  let closed = $state(false);
  let rows = $state<StoredAssertion[]>([]);
  let message = $state<string | null>(null);
  let form = $state(emptyReport());
  let reporting = $state(false);
  // One report: sent again after its answer was lost, it is the same sending (OF-1, H-043).
  let idempotencyKey = newIdempotencyKey();
  // The one step being filled in, on one assertion.
  let open = $state<{ id: string; version: number; to: Status } | null>(null);
  let reason = $state("");

  // A late answer for the patient the page has moved away from is dropped.
  let ticket = 0;
  let gone = false;
  onDestroy(() => (gone = true));

  // The chart calls this on the same visible looks as the banner. Keep unfinished forms.
  export function refresh() {
    return load(true);
  }

  async function load(background = false) {
    pending = true;
    const mine = ++ticket;
    const forId = patientId;
    const res = await loadAssertions(forId, { background });
    if (gone || mine !== ticket || forId !== patientId) return;
    pending = false;
    if (reading.keeps(res.status, background && status === 200)) return;
    if (open && !res.assertions.some((row) => row.id === open?.id)) {
      open = null;
      reason = "";
    }
    status = res.status;
    closed = res.not_viewable === true;
    rows = res.assertions;
  }
  $effect(() => {
    void patientId;
    status = null;
    rows = [];
    open = null;
    reporting = false;
    form = emptyReport();
    idempotencyKey = newIdempotencyKey();
    message = null;
    void load();
  });

  async function report(event: SubmitEvent) {
    event.preventDefault();
    await busy.run(async () => {
      message = null;
      const built = reportBody(form);
      if (!built.ok) {
        message = built.problem;
        return;
      }
      const res = await call(
        "POST",
        `/api/patients/${patientId}/death/assertions`,
        built.body,
        undefined,
        { idempotencyKey },
      );
      if (gone) return;
      await handle(res, (m) => (message = m), {
        ok: {
          say: TEXT.deathReported,
          then: async () => {
            reporting = false;
            form = emptyReport();
            idempotencyKey = newIdempotencyKey();
            await Promise.all([load(), onchange()]);
          },
        },
        conflict: { say: TEXT.deathConflict },
      });
    });
  }

  async function step(event: SubmitEvent, a: StoredAssertion) {
    event.preventDefault();
    if (!open || open.version !== a.version) return;
    const to = open.to;
    await busy.run(async () => {
      message = null;
      const built = stepBody(to, a.version, reason);
      if (!built.ok) {
        message = built.problem;
        return;
      }
      const res = await call(
        "PUT",
        `/api/patients/${patientId}/death/assertions/${a.id}`,
        built.body,
      );
      if (gone) return;
      await handle(res, (m) => (message = m), {
        ok: {
          say: TEXT.deathDone,
          then: async () => {
            open = null;
            await Promise.all([load(), onchange()]);
          },
        },
        conflict: { say: TEXT.deathConflict },
      });
    });
  }
</script>

<section aria-labelledby="death-h">
  <h2 id="death-h">{TEXT.deathTitle}</h2>
  {#if staleAt}
    <p role="alert">
      {TEXT.listMayBeOld.replace("{time}", () => staleAt ?? "")}
    </p>
  {/if}
  {#if status === null}
    <p>{TEXT.loading}</p>
  {:else if status === 403}
    <p>{closed ? TEXT.partNotViewable : TEXT.deathNotShown}</p>
  {:else if status !== 200}
    <p>{TEXT.deathCouldNot}</p>
  {:else if rows.length === 0}
    <!-- An older empty list cannot contradict a new warning, even while its refresh is pending. -->
    {#if asserted || reading.failed}
      <p role="status">{pending ? TEXT.loading : TEXT.deathCouldNot}</p>
    {:else}
      <p>{TEXT.deathNone}</p>
    {/if}
  {:else}
    <ul>
      {#each rows as a (a.id)}
        <li>
          <strong>{assertionLine(a, siteZone)}</strong>
          <p>{TEXT.deathReasonOf} {a.assertion.reason}</p>
          <WrittenUnseen of={a} />
          {#if open?.id === a.id}
            <form onsubmit={(e) => step(e, a)}>
              <p>
                {TEXT.deathStepTo.replace("{status}", statusText(open.to))}
              </p>
              <label for="death-r-{a.id}">{TEXT.deathReason}</label>
              <input
                id="death-r-{a.id}"
                bind:value={reason}
                autocomplete="off"
              />
              {#if open.version !== a.version}
                <p role="alert">{TEXT.deathConflict}</p>
              {/if}
              <button
                type="submit"
                disabled={busy.on || open.version !== a.version}
              >
                {TEXT.deathConfirm}
              </button>
              <button
                disabled={busy.on}
                type="button"
                onclick={() => (open = null)}
              >
                {TEXT.deathCancel}
              </button>
            </form>
          {:else}
            {#each stepsFor(a.assertion.status) as to (to)}
              <button
                disabled={busy.on}
                type="button"
                onclick={() => {
                  open = { id: a.id, version: a.version, to };
                  reason = "";
                  message = null;
                }}
              >
                {statusText(to)}
              </button>
            {/each}
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if reporting}
    <form onsubmit={report}>
      <label for="death-source">{TEXT.deathSource}</label>
      <select id="death-source" bind:value={form.source}>
        <option value=""></option>
        {#each SOURCES as s (s)}
          <option value={s}>{TEXT.deathSources[s]}</option>
        {/each}
      </select>
      <label for="death-date">{TEXT.deathDate}</label>
      <input id="death-date" bind:value={form.date} autocomplete="off" />
      <label for="death-no-date">{TEXT.deathNoDate}</label>
      <input
        id="death-no-date"
        bind:value={form.noDateReason}
        autocomplete="off"
      />
      <label for="death-reason">{TEXT.deathReason}</label>
      <input id="death-reason" bind:value={form.reason} autocomplete="off" />
      <button type="submit" disabled={busy.on}>{TEXT.deathReportSend}</button>
      <button
        disabled={busy.on}
        type="button"
        onclick={() => (reporting = false)}
      >
        {TEXT.deathCancel}
      </button>
    </form>
  {:else}
    <button disabled={busy.on} type="button" onclick={() => (reporting = true)}>
      {TEXT.deathReport}
    </button>
  {/if}
  <Said bind:message />
</section>

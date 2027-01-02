<script lang="ts">
  // Fluid entries (EM-4, H-111; UNREVIEWED wording): record one amount in or out, or why nobody measured it; change it with a
  // reason, or mark it entered in error (a clinician's act: the API refuses anyone else). An empty list never says that nothing
  // went in or came out. A period is added up only when asked, for the times that the reader gives, by the service; the answer
  // goes when an entry changes, because it is then of entries that are not these.
  import { untrack } from "svelte";
  import { Busy } from "#lib/busy.svelte.js";
  import { siteWhenText } from "./access-log.js";
  import { call } from "./api.js";
  import { handle } from "./answers.js";
  import EntryHistory from "./EntryHistory.svelte";
  import EntryLabels from "./EntryLabels.svelte";
  import {
    balanceLines,
    buildFluid,
    emptyFluid,
    FLUID_HOWS,
    FLUID_RECORD,
    fluidFormOf,
    fluidLine,
    instantOf,
    loadBalance,
    loadFluids,
    noTime,
    WAYS_IN,
    WAYS_OUT,
    type FluidBalance,
    type FluidList,
    type FluidRecord,
    type StoredFluid,
  } from "./fluid.js";
  import { newIdempotencyKey, SentNow } from "./idempotency.js";
  import { TEXT } from "./i18n.js";
  import { withheldText } from "./relative-history.js";
  import Said from "./Said.svelte";
  import SiteTimeInput from "./SiteTimeInput.svelte";
  import { siteInput, thisMinute } from "./vitals.js";
  import WrittenUnseen from "./WrittenUnseen.svelte";
  import WriteUnseen from "./WriteUnseen.svelte";

  /** How many entries are shown before the rest are asked for. The button says how many there are. */
  const SHOWN = 10;

  const busy = new Busy();
  const adding = new Busy();
  const sentNow = new SentNow();
  let {
    patientId,
    refresh = null,
    siteZone = "UTC",
    entryZone = undefined,
  }: {
    patientId: string;
    refresh?: string | null;
    siteZone?: string;
    /** The zone a typed time is read in; absent when none is set, and none can then be typed (CQ-48). */
    entryZone?: string;
  } = $props();
  let ticket = 0;
  let balanceTicket = 0;

  let loaded = $state<FluidList | null>(null);
  let loadProblem = $state<string | null>(null);
  let message = $state<string | null>(null);
  // The patient's refusal closes the list, and this reader may still record (OQ-DR14).
  let unseen = $state(false);
  let all = $state(false);

  let from = $state(noTime());
  let to = $state(noTime());
  let balance = $state.raw<FluidBalance | null>(null);
  let balanceProblem = $state<string | null>(null);

  let form = $state(emptyFluid());
  // The entry being changed, and the one being marked entered in error: one at a time.
  let changing = $state<StoredFluid | null>(null);
  let marking = $state<string | null>(null);
  let why = $state("");
  let idempotencyKey = newIdempotencyKey();

  const line = (r: FluidRecord) => fluidLine(r, siteZone);

  function settle() {
    form = emptyFluid();
    changing = marking = null;
    why = "";
    sentNow.drop("at");
    idempotencyKey = newIdempotencyKey();
  }

  function noBalance() {
    balanceTicket++;
    balance = null;
    balanceProblem = null;
  }

  async function load() {
    const forId = patientId;
    const mine = ++ticket;
    noBalance();
    const res = await loadFluids(forId);
    if (forId !== patientId || mine !== ticket) return;
    unseen = res.mayWrite;
    loaded = res.data;
    if (!unseen && [401, 403, 404].includes(res.status)) settle();
    loadProblem =
      res.notViewable && !unseen
        ? TEXT.partNotViewable
        : res.data || res.status === 403
          ? null
          : TEXT.fbLoadFailed;
  }

  let draftPatient: string | undefined;
  $effect(() => {
    const forId = patientId;
    void refresh;
    untrack(() => {
      loaded = null;
      loadProblem = message = null;
      unseen = all = false;
      from = noTime();
      to = noTime();
      // Only a new entry and its retry key can survive a recheck (AD-92).
      // A correction or mark belongs to a row that may no longer be visible.
      if (draftPatient !== forId || changing || marking) settle();
      draftPatient = forId;
      void load();
    });
  });

  async function addUp() {
    noBalance();
    const start = instantOf(from, entryZone, thisMinute());
    if ("problem" in start) {
      balanceProblem = `${TEXT.fbFrom}: ${start.problem}`;
      return;
    }
    const end = instantOf(to, entryZone, thisMinute());
    if ("problem" in end) {
      balanceProblem = `${TEXT.fbTo}: ${end.problem}`;
      return;
    }
    if (Date.parse(start.at) >= Date.parse(end.at)) {
      balanceProblem = TEXT.fbEndFirst;
      return;
    }
    const forId = patientId;
    const mine = balanceTicket;
    const res = await loadBalance(forId, start.at, end.at);
    if (forId !== patientId || mine !== balanceTicket) return;
    balance = res.status === 200 ? res.body : null;
    balanceProblem = balance ? null : TEXT.wsUnreadable;
  }

  /** Say what came of a write. Saved, or changed by someone else meanwhile: nothing of it stays, and the list is read. */
  async function answered(res: { status: number; body: unknown }) {
    const then = async () => {
      settle();
      await load();
    };
    sentNow.answered(res.status);
    await handle(res, (m) => (message = m), {
      ok: { say: TEXT.rfSaved, then },
      conflict: { say: TEXT.rfChanged, then },
    });
  }

  function built() {
    if (!form.at.now) sentNow.drop("at");
    return buildFluid(form, entryZone, form.at.now ? sentNow.at("at") : "");
  }

  async function record() {
    message = null;
    const made = built();
    if ("problem" in made) {
      message = made.problem;
      return;
    }
    await answered(
      await call(
        "POST",
        `/api/patients/${patientId}/fluid-entries`,
        { record: made.record },
        undefined,
        { idempotencyKey },
      ),
    );
  }

  /** A new version of `s`: the change in the form, or that it was entered in error. */
  async function change(listed: StoredFluid) {
    // The version the form was filled from, not a newer one that the list now shows (ERV-6).
    const s = changing ?? listed;
    message = null;
    const made = changing
      ? built()
      : { record: { ...s.record, status: "entered-in-error" } };
    if ("problem" in made) {
      message = made.problem;
      return;
    }
    if (!why.trim()) {
      message = TEXT.rfWhyNeeded;
      return;
    }
    await answered(
      await call("PUT", `/api/patients/${patientId}/fluid-entries/${s.id}`, {
        record: made.record,
        expected_version: s.version,
        reason: why.trim(),
      }),
    );
  }
</script>

{#snippet fields(id: string)}
  <label for="{id}-route">{TEXT.fbRoute}</label>
  <select id="{id}-route" bind:value={form.route}>
    <option value="" disabled>{TEXT.anChoose}</option>
    <optgroup label={TEXT.fbIn}>
      {#each WAYS_IN as r (r)}
        <option value={r}>{TEXT.fbRoutes[r]}</option>
      {/each}
    </optgroup>
    <optgroup label={TEXT.fbOut}>
      {#each WAYS_OUT as r (r)}
        <option value={r}>{TEXT.fbRoutes[r]}</option>
      {/each}
    </optgroup>
  </select>
  <SiteTimeInput
    id="{id}-at"
    label={TEXT.fbAt}
    zone={entryZone}
    kept={form.at.was && siteInput(form.at.was, entryZone)}
    bind:value={form.at.wall}
    bind:instant={form.at.instant}
    bind:now={form.at.now}
  />
  <label>
    <input id="{id}-over" type="checkbox" bind:checked={form.over} />
    {TEXT.fbOver}
  </label>
  {#if form.over}
    <SiteTimeInput
      id="{id}-since"
      label={TEXT.fbSince}
      zone={entryZone}
      kept={form.since.was && siteInput(form.since.was, entryZone)}
      bind:value={form.since.wall}
      bind:instant={form.since.instant}
      past
    />
  {/if}
  <label>
    <input id="{id}-known" type="checkbox" bind:checked={form.known} />
    {TEXT.fbKnown}
  </label>
  {#if form.known}
    <label for="{id}-amount">{TEXT.fbAmount}</label>
    <input
      id="{id}-amount"
      inputmode="decimal"
      autocomplete="off"
      bind:value={form.volume}
    />
    <label for="{id}-how">{TEXT.fbHow}</label>
    <select id="{id}-how" bind:value={form.how}>
      <option value="" disabled>{TEXT.anChoose}</option>
      {#each FLUID_HOWS as h (h)}
        <option value={h}>{TEXT.nuHows[h]}</option>
      {/each}
    </select>
  {:else}
    <label for="{id}-why">{TEXT.fbWhy}</label>
    <input
      id="{id}-why"
      maxlength="500"
      autocomplete="off"
      bind:value={form.why}
    />
  {/if}
  <label for="{id}-note">{TEXT.fbNote}</label>
  <input
    id="{id}-note"
    maxlength="500"
    autocomplete="off"
    bind:value={form.note}
  />
{/snippet}

{#if loaded || loadProblem || unseen}
  <section aria-labelledby="fluid-h">
    <h2 id="fluid-h">{TEXT.fbTitle}</h2>
    <p role="note">{TEXT.fbIntro}</p>
    {#if loadProblem}
      <p role="status"><strong>{loadProblem}</strong></p>
    {:else if loaded}
      {const hidden = $derived(withheldText(loaded))}
      {#if hidden}<p><strong>{hidden}</strong></p>{/if}
      {#if loaded.entries.length === 0}
        {#if !hidden}<p>{TEXT.fbNone}</p>{/if}
      {:else}
        <ul>
          {#each all ? loaded.entries : loaded.entries.slice(0, SHOWN) as s (s.id)}
            <li>
              {line(s.record)}
              {#if s.patient_id !== patientId}· {TEXT.refusalFromMerged}{/if}
              <WrittenUnseen of={s} />
              {#key s.version}
                <EntryHistory
                  {patientId}
                  kind="fluid-entries"
                  id={s.id}
                  shape={FLUID_RECORD}
                  {line}
                  {siteZone}
                />
              {/key}
              <EntryLabels
                {patientId}
                kind="fluid-entries"
                id={s.id}
                labels={s.labels ?? []}
                say={(m) => (message = m)}
                onchange={load}
                {siteZone}
              />
              {#if s.record.status !== "entered-in-error"}
                <button
                  disabled={busy.on || adding.on}
                  type="button"
                  onclick={() => {
                    settle();
                    message = null;
                    changing = s;
                    form = fluidFormOf(s.record, entryZone);
                  }}
                >
                  {TEXT.plChange}
                </button>
                <button
                  disabled={busy.on || adding.on}
                  type="button"
                  onclick={() => {
                    settle();
                    message = null;
                    marking = s.id;
                  }}
                >
                  {TEXT.rfError}
                </button>
                {#if changing?.id === s.id || marking === s.id}
                  <form
                    onsubmit={(e) => {
                      e.preventDefault();
                      void busy.run(() => change(s));
                    }}
                  >
                    {#if changing}{@render fields("fb-change")}{/if}
                    <label for="fb-reason">
                      {changing ? TEXT.plWhy : TEXT.rfErrorWhy}
                    </label>
                    <input
                      id="fb-reason"
                      maxlength="500"
                      autocomplete="off"
                      bind:value={why}
                    />
                    <button type="submit" disabled={busy.on}>
                      {TEXT.rfSaveChange}
                    </button>
                    <button
                      disabled={busy.on || adding.on}
                      type="button"
                      onclick={settle}
                    >
                      {TEXT.rfCancel}
                    </button>
                  </form>
                {/if}
              {/if}
            </li>
          {/each}
        </ul>
        {#if !all && loaded.entries.length > SHOWN}
          <button type="button" onclick={() => (all = true)}>
            {TEXT.fbShowAll.replace("{n}", String(loaded.entries.length))}
          </button>
        {/if}
        <h3>{TEXT.fbPeriod}</h3>
        <form
          onsubmit={(e) => {
            e.preventDefault();
            void adding.run(addUp);
          }}
        >
          <SiteTimeInput
            id="fb-from"
            label={TEXT.fbFrom}
            zone={entryZone}
            bind:value={from.wall}
            bind:instant={from.instant}
            past
          />
          <SiteTimeInput
            id="fb-to"
            label={TEXT.fbTo}
            zone={entryZone}
            bind:value={to.wall}
            bind:instant={to.instant}
            bind:now={to.now}
          />
          <button type="submit" disabled={adding.on}>{TEXT.fbPeriod}</button>
        </form>
        <div role="status">
          {#if balanceProblem}
            <p><strong>{balanceProblem}</strong></p>
          {:else if balance}
            <p>
              {siteWhenText(balance.from, siteZone)} – {siteWhenText(
                balance.to,
                siteZone,
              )}
            </p>
            {#each balanceLines(balance) as words, i (i)}
              <p>
                {#if i === 0}<strong>{words}</strong>{:else}{words}{/if}
              </p>
            {/each}
          {/if}
        </div>
      {/if}
    {:else if unseen}
      <WriteUnseen />
    {/if}
    {#if (loaded || unseen) && !changing && !marking}
      <h3>{TEXT.fbRecord}</h3>
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void busy.run(record);
        }}
      >
        {@render fields("fb")}
        <button type="submit" disabled={busy.on}>{TEXT.fbRecord}</button>
      </form>
    {/if}
    <Said bind:message />
  </section>
{/if}

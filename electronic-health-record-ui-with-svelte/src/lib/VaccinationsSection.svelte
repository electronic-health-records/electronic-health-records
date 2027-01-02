<script lang="ts">
  // Vaccinations (RC-5, H-109; UNREVIEWED wording): record a dose given, one not given, or that there was none before; change
  // an entry with a reason; mark one entered in error (a clinician's act: the API refuses anyone else). An empty list never
  // says that the person has had none. Where they stand in the schedule is read only when asked for, with where the figures
  // are from, that no clinician has reviewed them, and what they leave out.
  import { untrack } from "svelte";
  import { Busy } from "#lib/busy.svelte.js";
  import { call } from "./api.js";
  import { handle } from "./answers.js";
  import EntryHistory from "./EntryHistory.svelte";
  import EntryLabels from "./EntryLabels.svelte";
  import { newIdempotencyKey } from "./idempotency.js";
  import { ltr, TEXT } from "./i18n.js";
  import { withheldText } from "./relative-history.js";
  import Said from "./Said.svelte";
  import {
    againstText,
    buildVaccination,
    detailText,
    DISEASE_WORDS,
    DISEASES,
    emptyVaccination,
    EVIDENCE,
    loadSchedule,
    loadVaccinations,
    OUTCOMES,
    outcomeText,
    standingText,
    VACCINATION_RECORD,
    vaccinationFormOf,
    vaccinationLine,
    type Schedule,
    type StoredVaccination,
    type VaccinationList,
  } from "./vaccinations.js";
  import WrittenUnseen from "./WrittenUnseen.svelte";
  import WriteUnseen from "./WriteUnseen.svelte";

  const busy = new Busy();
  let {
    patientId,
    refresh = null,
    siteZone = "UTC",
  }: {
    patientId: string;
    refresh?: string | null;
    siteZone?: string;
  } = $props();
  let ticket = 0;
  let scheduleTicket = 0;

  let loaded = $state<VaccinationList | null>(null);
  let loadProblem = $state<string | null>(null);
  let message = $state<string | null>(null);
  // The patient's refusal closes the list, and this reader may still record (OQ-DR14).
  let unseen = $state(false);

  let standingOpen = $state(false);
  let schedule = $state.raw<Schedule | null>(null);
  let scheduleProblem = $state<string | null>(null);

  let form = $state(emptyVaccination());
  // The entry being changed, and the one being marked entered in error: one at a time.
  let changing = $state<StoredVaccination | null>(null);
  let marking = $state<string | null>(null);
  let why = $state("");
  let idempotencyKey = newIdempotencyKey();

  const set = $derived(schedule?.schedule ?? null);
  const questionsUnavailable = $derived(
    form.asking && form.outcome !== "none-before" && (!loaded || !set),
  );
  // Only the definition of the questions, never the patient's standing or findings.
  let previousQuestions: string | undefined;
  const found = (id: string) =>
    schedule?.questions_found.find((f) => f.id === id)?.finding;

  function settle() {
    form = emptyVaccination();
    changing = marking = null;
    why = "";
    idempotencyKey = newIdempotencyKey();
  }

  async function load() {
    const forId = patientId;
    const mine = ++ticket;
    const res = await loadVaccinations(forId);
    if (forId !== patientId || mine !== ticket) return;
    unseen = res.mayWrite;
    loaded = res.data;
    if (!unseen && [401, 403, 404].includes(res.status)) {
      settle();
      message = null;
    }
    loadProblem =
      res.notViewable && !unseen
        ? TEXT.partNotViewable
        : res.data || res.status === 403
          ? null
          : TEXT.vxLoadFailed;
    // What was worked out is from the list as it was.
    if (loaded && (schedule || standingOpen || form.asking))
      await readSchedule();
  }

  async function readSchedule() {
    const forId = patientId;
    const mine = ++scheduleTicket;
    const res = await loadSchedule(forId);
    if (forId !== patientId || mine !== scheduleTicket) return;
    schedule = res.status === 200 ? res.body : null;
    scheduleProblem = schedule ? null : TEXT.wsUnreadable;
    if (set) {
      const questions = JSON.stringify([
        set.id,
        set.questions
          .toSorted((a, b) => a.id.localeCompare(b.id))
          .map((q) => [q.id, q.text, q.live_only, q.source]),
      ]);
      // Even a reused question ID can carry new wording. Require a new live
      // choice before saving, and never attach an old answer to a new question.
      if (previousQuestions !== undefined && previousQuestions !== questions) {
        form.answers = {};
        form.live = "";
      }
      previousQuestions = questions;
    }
  }

  let draftPatient: string | undefined;
  $effect(() => {
    const forId = patientId;
    void refresh;
    untrack(() => {
      scheduleTicket++;
      loaded = schedule = null;
      loadProblem = scheduleProblem = null;
      standingOpen = unseen = false;
      // An unrelated list can close. A new entry and its retry key still belong
      // to this patient, but a correction or error mark depends on a visible row.
      if (draftPatient !== forId || changing || marking) {
        settle();
        previousQuestions = undefined;
        message = null;
      } else if (message !== TEXT.saveUnknown) {
        message = null;
      }
      draftPatient = forId;
      void load();
    });
  });

  /** Say what came of a write. Saved, or changed by someone else meanwhile: nothing of it stays, and the list is read. */
  async function answered(pending: Promise<{ status: number; body: unknown }>) {
    const draft = form;
    const res = await pending;
    if (draft !== form) return;
    const then = async () => {
      settle();
      await load();
    };
    await handle(res, (m) => (message = m), {
      ok: { say: TEXT.rfSaved, then },
      conflict: { say: TEXT.rfChanged, then },
    });
  }

  async function record() {
    if (questionsUnavailable) return;
    message = null;
    const built = buildVaccination(form, set);
    if ("problem" in built) {
      message = built.problem;
      return;
    }
    await answered(
      call(
        "POST",
        `/api/patients/${patientId}/vaccinations`,
        { record: built.record },
        undefined,
        { idempotencyKey },
      ),
    );
  }

  /** A new version of `s`: the change in the form, or that it was entered in error. */
  async function change(listed: StoredVaccination) {
    // The version the form was filled from, not a newer one that the list now shows (ERV-6).
    const s = changing ?? listed;
    message = null;
    const built = changing
      ? buildVaccination(form, set, s.record)
      : { record: { ...s.record, status: "entered-in-error" } };
    if ("problem" in built) {
      message = built.problem;
      return;
    }
    if (!why.trim()) {
      message = TEXT.rfWhyNeeded;
      return;
    }
    await answered(
      call("PUT", `/api/patients/${patientId}/vaccinations/${s.id}`, {
        record: built.record,
        expected_version: s.version,
        reason: why.trim(),
      }),
    );
  }
</script>

{#snippet fields(id: string, asks: boolean)}
  <label for="{id}-outcome">{TEXT.vxOutcome}</label>
  <select id="{id}-outcome" bind:value={form.outcome}>
    <option value="" disabled>{TEXT.anChoose}</option>
    {#each OUTCOMES as o (o)}<option value={o}>
        {TEXT.vxOutcomes[o]}
      </option>{/each}
  </select>
  {#if form.outcome !== "none-before"}
    <label for="{id}-vaccine">{TEXT.vxVaccine}</label>
    <input
      id="{id}-vaccine"
      maxlength="120"
      autocomplete="off"
      bind:value={form.vaccine}
    />
    <fieldset>
      <legend>{TEXT.vxAgainst}</legend>
      {#each DISEASE_WORDS as d (d)}
        <label>
          <input
            id="{id}-against-{d}"
            type="checkbox"
            value={d}
            bind:group={form.against}
          />
          <bdi lang="en">{DISEASES[d]}</bdi>
        </label>
      {/each}
    </fieldset>
  {/if}
  {#if form.outcome === "given"}
    <label>
      <input id="{id}-day-known" type="checkbox" bind:checked={form.dayKnown} />
      {TEXT.vxDayKnown}
    </label>
  {/if}
  {#if form.dayKnown || form.outcome !== "given"}
    <label for="{id}-on">{TEXT.vxOn}</label>
    <input id="{id}-on" type="date" bind:value={form.on} />
  {:else}
    <label for="{id}-on-why">{TEXT.vxOnNotKnown}</label>
    <input
      id="{id}-on-why"
      maxlength="500"
      autocomplete="off"
      bind:value={form.onNotKnown}
    />
  {/if}
  <label for="{id}-evidence">{TEXT.implantSource}</label>
  <select id="{id}-evidence" bind:value={form.evidence}>
    <option value="" disabled>{TEXT.anChoose}</option>
    {#each EVIDENCE as e (e)}<option value={e}>
        {TEXT.vxEvidence[e]}
      </option>{/each}
  </select>
  {#if form.outcome === "not-given" || form.outcome === "none-before"}
    <label for="{id}-because">{TEXT.vxBecause}</label>
    <input
      id="{id}-because"
      maxlength="500"
      autocomplete="off"
      bind:value={form.because}
    />
  {/if}
  {#if form.outcome === "given"}
    <label>
      <input
        id="{id}-batch-known"
        type="checkbox"
        bind:checked={form.batchKnown}
      />
      {TEXT.vxBatchKnown}
    </label>
    {#if form.batchKnown}
      <label for="{id}-batch">{TEXT.vxBatch}</label>
      <input
        id="{id}-batch"
        maxlength="80"
        autocomplete="off"
        bind:value={form.batch}
      />
    {:else}
      <label for="{id}-batch-why">{TEXT.vxBatchNotKnown}</label>
      <input
        id="{id}-batch-why"
        maxlength="500"
        autocomplete="off"
        bind:value={form.batchNotKnown}
      />
    {/if}
    <label for="{id}-expires">{TEXT.vxExpires}</label>
    <input
      id="{id}-expires"
      placeholder="2030-01-31, 2030-01"
      autocomplete="off"
      bind:value={form.expires}
    />
    <label for="{id}-site">{TEXT.vxSite}</label>
    <input
      id="{id}-site"
      maxlength="500"
      autocomplete="off"
      bind:value={form.site}
    />
  {/if}
  {#if (asks || form.asking) && form.outcome !== "none-before"}
    <label>
      <input
        id="{id}-asking"
        type="checkbox"
        bind:checked={form.asking}
        onchange={() => {
          if (asks && form.asking && !schedule) void readSchedule();
        }}
      />
      {TEXT.vxAsk}
    </label>
    {#if asks && form.asking && set}
      <label for="{id}-live">{TEXT.vxLive}</label>
      <select id="{id}-live" bind:value={form.live}>
        <option value="" disabled>{TEXT.anChoose}</option>
        <option value="yes">{TEXT.anKnown.yes}</option>
        <option value="no">{TEXT.anKnown.no}</option>
      </select>
      {#each set.questions as q (q.id)}
        {#if form.live === "yes" || !q.live_only}
          <label for="{id}-q-{q.id}"><bdi lang="en">{q.text}</bdi></label>
          <select
            id="{id}-q-{q.id}"
            bind:value={
              () => form.answers[q.id] ?? "", (v) => (form.answers[q.id] = v)
            }
          >
            <option value="">{TEXT.rhNotStated}</option>
            <option value="yes">{TEXT.anKnown.yes}</option>
            <option value="no">{TEXT.anKnown.no}</option>
            <option value="not-sure">{TEXT.vxNotSure}</option>
          </select>
        {/if}
      {/each}
    {:else if form.asking}
      <p role="status">
        {asks
          ? (scheduleProblem ?? (schedule ? TEXT.vxNoSchedule : TEXT.loading))
          : TEXT.wsUnreadable}
      </p>
    {/if}
  {/if}
{/snippet}

{#if loaded || loadProblem || unseen}
  <section aria-labelledby="vaccinations-h">
    <h2 id="vaccinations-h">{TEXT.vxTitle}</h2>
    <p role="note">{TEXT.vxIntro}</p>
    {#if loadProblem}
      <p role="status"><strong>{loadProblem}</strong></p>
    {:else if loaded}
      {const hidden = $derived(withheldText(loaded))}
      {#if hidden}<p><strong>{hidden}</strong></p>{/if}
      {#if loaded.entries.length === 0}
        {#if !hidden}<p>{TEXT.vxNone}</p>{/if}
      {:else}
        <ul>
          {#each loaded.entries as s (s.id)}
            {const finding = $derived(found(s.id))}
            <li>
              <strong>{outcomeText(s.record)}</strong>
              {#if s.record.vaccine}· {s.record.vaccine}{/if}
              {#if s.record.against?.length}
                · <bdi lang="en">{againstText(s.record)}</bdi>
              {/if}
              · {detailText(s.record)}
              {#if finding}· {TEXT.vxFound[finding]}{/if}
              {#if s.patient_id !== patientId}· {TEXT.refusalFromMerged}{/if}
              <WrittenUnseen of={s} />
              {#key s.version}
                <EntryHistory
                  {patientId}
                  kind="vaccinations"
                  id={s.id}
                  shape={VACCINATION_RECORD}
                  line={vaccinationLine}
                  {siteZone}
                />
              {/key}
              <EntryLabels
                {patientId}
                kind="vaccinations"
                id={s.id}
                labels={s.labels ?? []}
                say={(m) => (message = m)}
                onchange={load}
                {siteZone}
              />
              {#if s.record.status !== "entered-in-error"}
                <button
                  disabled={busy.on}
                  type="button"
                  onclick={() => {
                    settle();
                    message = null;
                    changing = s;
                    form = vaccinationFormOf(s.record);
                  }}
                >
                  {TEXT.plChange}
                </button>
                <button
                  disabled={busy.on}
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
                    {#if changing}{@render fields("vx-change", false)}{/if}
                    <label for="vx-why">
                      {changing ? TEXT.plWhy : TEXT.rfErrorWhy}
                    </label>
                    <input
                      id="vx-why"
                      maxlength="500"
                      autocomplete="off"
                      bind:value={why}
                    />
                    <button type="submit" disabled={busy.on}>
                      {TEXT.rfSaveChange}
                    </button>
                    <button disabled={busy.on} type="button" onclick={settle}>
                      {TEXT.rfCancel}
                    </button>
                  </form>
                {/if}
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
      <button
        type="button"
        aria-expanded={standingOpen}
        onclick={() => {
          standingOpen = !standingOpen;
          if (standingOpen && !schedule) void readSchedule();
        }}
      >
        {TEXT.vxStanding}
      </button>
      {#if standingOpen}
        {#if scheduleProblem}
          <p role="status"><strong>{scheduleProblem}</strong></p>
        {:else if !schedule}
          <p role="status">{TEXT.loading}</p>
        {:else if !set}
          <p>{TEXT.vxNoSchedule}</p>
        {:else if schedule.stopped}
          <p>{TEXT.vxStopped}</p>
        {:else}
          <p role="note">
            {TEXT.vxStandingIntro}
            {#if !set.reviewed_by}<strong>{TEXT.vxNotReviewed}</strong>{/if}
          </p>
          <dl>
            {#each schedule.standing as s (s.against)}
              <dt><bdi lang="en">{DISEASES[s.against]}</bdi></dt>
              <dd>
                {standingText(s)}
                <br /><small lang="en">{s.note} {s.source}</small>
              </dd>
            {/each}
          </dl>
          <h3>{TEXT.vxNotCovers}</h3>
          <ul lang="en">
            {#each set.not_covered as n (n)}<li>{n}</li>{/each}
          </ul>
          <p lang="en">
            {set.title}, {set.publisher}, {ltr(set.read_on)}. {set.licence}
          </p>
          <ul lang="en">
            {#each set.documents as d (d.url)}
              <li>{d.title}, {d.edition}, {ltr(d.url)}</li>
            {/each}
          </ul>
        {/if}
      {/if}
    {:else if unseen}
      <WriteUnseen />
    {/if}
    {#if (loaded || unseen) && !changing && !marking}
      <h3>{TEXT.vxRecord}</h3>
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void busy.run(record);
        }}
      >
        {@render fields("vx", loaded !== null)}
        <button type="submit" disabled={busy.on || questionsUnavailable}>
          {TEXT.vxRecord}
        </button>
      </form>
    {/if}
    <Said bind:message />
  </section>
{/if}

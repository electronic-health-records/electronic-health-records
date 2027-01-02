<script lang="ts">
  // Nutrition assessments (EM-3, H-110; UNREVIEWED wording): record one, change it with a reason, or mark it entered in error
  // (a clinician's act: the API refuses anyone else). An empty list never says that nobody assessed the person. What the
  // published criteria say is read only when asked for, assessment by assessment, with where they are from, that no clinician
  // has reviewed them, and that it is no diagnosis.
  import { untrack } from "svelte";
  import { Busy } from "#lib/busy.svelte.js";
  import { call } from "./api.js";
  import { handle } from "./answers.js";
  import EntryHistory from "./EntryHistory.svelte";
  import EntryLabels from "./EntryLabels.svelte";
  import { newIdempotencyKey } from "./idempotency.js";
  import { ltr, TEXT } from "./i18n.js";
  import {
    appliedText,
    buildNutrition,
    DEFINITIONS,
    emptyNutrition,
    FOUND,
    foundText,
    HOWS,
    loadCriteria,
    loadNutrition,
    MUSCLES,
    NUTRITION_RECORD,
    nutritionFormOf,
    nutritionLine,
    REFERENCES,
    SEEN,
    seenText,
    type Criteria,
    type NutritionList,
    type StoredNutrition,
  } from "./nutrition.js";
  import { withheldText } from "./relative-history.js";
  import Said from "./Said.svelte";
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
  let criteriaTicket = 0;

  let loaded = $state<NutritionList | null>(null);
  let loadProblem = $state<string | null>(null);
  let message = $state<string | null>(null);
  // The patient's refusal closes the list, and this reader may still record (OQ-DR14).
  let unseen = $state(false);

  let criteriaOpen = $state(false);
  let criteria = $state.raw<Criteria | null>(null);
  let criteriaProblem = $state<string | null>(null);

  let form = $state(emptyNutrition());
  // The entry being changed, and the one being marked entered in error: one at a time.
  let changing = $state<StoredNutrition | null>(null);
  let marking = $state<string | null>(null);
  let why = $state("");
  let idempotencyKey = newIdempotencyKey();

  // Only of the version that is shown: an answer about another one is no answer.
  const said = (s: StoredNutrition) =>
    criteria?.assessments.find((a) => a.id === s.id && a.version === s.version);

  function settle() {
    form = emptyNutrition();
    changing = marking = null;
    why = "";
    idempotencyKey = newIdempotencyKey();
  }

  async function load() {
    const forId = patientId;
    const mine = ++ticket;
    const res = await loadNutrition(forId);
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
          : TEXT.nuLoadFailed;
    if (criteriaOpen) await readCriteria();
  }

  async function readCriteria() {
    const forId = patientId;
    const mine = ++criteriaTicket;
    const res = await loadCriteria(forId);
    if (forId !== patientId || mine !== criteriaTicket) return;
    criteria = res.status === 200 ? res.body : null;
    criteriaProblem = criteria ? null : TEXT.wsUnreadable;
  }

  let draftPatient: string | undefined;
  $effect(() => {
    const forId = patientId;
    void refresh;
    untrack(() => {
      criteriaTicket++;
      loaded = criteria = null;
      loadProblem = criteriaProblem = null;
      criteriaOpen = unseen = false;
      // Another list may have closed. Keep only a new assessment for this patient,
      // including its retry key. A correction or error mark belongs to a particular row.
      if (draftPatient !== forId || changing || marking) {
        settle();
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
    // A reply from a discarded form must not clear or announce success on its replacement.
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
    message = null;
    const built = buildNutrition(form);
    if ("problem" in built) {
      message = built.problem;
      return;
    }
    await answered(
      call(
        "POST",
        `/api/patients/${patientId}/nutrition-assessments`,
        { record: built.record },
        undefined,
        { idempotencyKey },
      ),
    );
  }

  /** A new version of `s`: the change in the form, or that it was entered in error. */
  async function change(listed: StoredNutrition) {
    // The version the form was filled from, not a newer one that the list now shows (ERV-6).
    const s = changing ?? listed;
    message = null;
    const built = changing
      ? buildNutrition(form)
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
      call("PUT", `/api/patients/${patientId}/nutrition-assessments/${s.id}`, {
        record: built.record,
        expected_version: s.version,
        reason: why.trim(),
      }),
    );
  }
</script>

{#snippet hows()}
  <option value="" disabled>{TEXT.anChoose}</option>
  {#each HOWS as h (h)}<option value={h}>{TEXT.nuHows[h]}</option>{/each}
{/snippet}

{#snippet fields(id: string)}
  <label for="{id}-on">{TEXT.nuOn}</label>
  <input id="{id}-on" type="date" bind:value={form.on} />
  <label>
    <input
      id="{id}-weight-known"
      type="checkbox"
      bind:checked={form.weightKnown}
    />
    {TEXT.nuWeightKnown}
  </label>
  {#if form.weightKnown}
    <label for="{id}-weight">{TEXT.nuWeight}</label>
    <input
      id="{id}-weight"
      inputmode="decimal"
      autocomplete="off"
      bind:value={form.weight}
    />
    <label for="{id}-how">{TEXT.nuHow}</label>
    <select id="{id}-how" bind:value={form.weightHow}>{@render hows()}</select>
  {:else}
    <label for="{id}-weight-why">{TEXT.nuWeightWhy}</label>
    <input
      id="{id}-weight-why"
      maxlength="500"
      autocomplete="off"
      bind:value={form.weightWhy}
    />
  {/if}
  <label>
    <input
      id="{id}-height-known"
      type="checkbox"
      bind:checked={form.heightKnown}
    />
    {TEXT.nuHeightKnown}
  </label>
  {#if form.heightKnown}
    <label for="{id}-height">{TEXT.nuHeight}</label>
    <input
      id="{id}-height"
      inputmode="decimal"
      autocomplete="off"
      bind:value={form.height}
    />
  {:else}
    <label for="{id}-height-why">{TEXT.nuHeightWhy}</label>
    <input
      id="{id}-height-why"
      maxlength="500"
      autocomplete="off"
      bind:value={form.heightWhy}
    />
  {/if}
  <label for="{id}-earlier">{TEXT.nuEarlier}</label>
  <input
    id="{id}-earlier"
    inputmode="decimal"
    autocomplete="off"
    bind:value={form.earlier}
  />
  <label for="{id}-earlier-on">{TEXT.nuEarlierOn}</label>
  <input id="{id}-earlier-on" type="date" bind:value={form.earlierOn} />
  <label for="{id}-earlier-how">{TEXT.nuEarlierHow}</label>
  <select id="{id}-earlier-how" bind:value={form.earlierHow}>
    {@render hows()}
  </select>
  <label for="{id}-reference">{TEXT.nuReference}</label>
  <select id="{id}-reference" bind:value={form.reference}>
    <option value="">{TEXT.rhNotStated}</option>
    {#each REFERENCES as r (r)}
      <option value={r}>{TEXT.nuReferences[r]}</option>
    {/each}
  </select>
  <label for="{id}-muscle">{TEXT.nuMuscle}</label>
  <select
    id="{id}-muscle"
    aria-describedby="{id}-muscle-is"
    bind:value={form.muscle}
  >
    <option value="" disabled>{TEXT.anChoose}</option>
    {#each MUSCLES as m (m)}
      <option value={m}>{TEXT.nuMuscles[m]}</option>
    {/each}
  </select>
  <p id="{id}-muscle-is" lang="en" dir="ltr">
    <small>{DEFINITIONS.muscle}</small>
  </p>
  <label for="{id}-intake">{TEXT.nuIntake}</label>
  <select
    id="{id}-intake"
    aria-describedby="{id}-intake-is"
    bind:value={form.intake}
  >
    <option value="" disabled>{TEXT.anChoose}</option>
    {#each SEEN as s (s)}<option value={s}>{seenText(s)}</option>{/each}
  </select>
  <p id="{id}-intake-is" lang="en" dir="ltr">
    <small>{DEFINITIONS.reduced_intake}</small>
  </p>
  <label for="{id}-inflammation">{TEXT.nuInflammation}</label>
  <select
    id="{id}-inflammation"
    aria-describedby="{id}-inflammation-is"
    bind:value={form.inflammation}
  >
    <option value="" disabled>{TEXT.anChoose}</option>
    {#each SEEN as s (s)}<option value={s}>{seenText(s)}</option>{/each}
  </select>
  <p id="{id}-inflammation-is" lang="en" dir="ltr">
    <small>{DEFINITIONS.inflammation}</small>
  </p>
  <label for="{id}-tool">{TEXT.nuTool}</label>
  <input
    id="{id}-tool"
    maxlength="500"
    autocomplete="off"
    bind:value={form.tool}
  />
  <label for="{id}-result">{TEXT.nuResult}</label>
  <input
    id="{id}-result"
    maxlength="500"
    autocomplete="off"
    bind:value={form.result}
  />
  <label for="{id}-found">{TEXT.nuFound}</label>
  <select id="{id}-found" bind:value={form.found}>
    <option value="">{TEXT.rhNotStated}</option>
    {#each FOUND as f (f)}<option value={f}>{foundText(f)}</option>{/each}
  </select>
  <label for="{id}-note">{TEXT.nuNote}</label>
  <input
    id="{id}-note"
    maxlength="500"
    autocomplete="off"
    bind:value={form.note}
  />
{/snippet}

{#if loaded || loadProblem || unseen}
  <section aria-labelledby="nutrition-h">
    <h2 id="nutrition-h">{TEXT.nuTitle}</h2>
    <p role="note">{TEXT.nuIntro}</p>
    {#if loadProblem}
      <p role="status"><strong>{loadProblem}</strong></p>
    {:else if loaded}
      {const hidden = $derived(withheldText(loaded))}
      {#if hidden}<p><strong>{hidden}</strong></p>{/if}
      {#if loaded.entries.length === 0}
        {#if !hidden}<p>{TEXT.nuNone}</p>{/if}
      {:else}
        <ul>
          {#each loaded.entries as s (s.id)}
            {const applied = $derived(said(s))}
            <li>
              {nutritionLine(s.record)}
              {#if applied}
                <br /><strong>{appliedText(applied)}</strong>
              {/if}
              {#if s.patient_id !== patientId}· {TEXT.refusalFromMerged}{/if}
              <WrittenUnseen of={s} />
              {#key s.version}
                <EntryHistory
                  {patientId}
                  kind="nutrition-assessments"
                  id={s.id}
                  shape={NUTRITION_RECORD}
                  line={nutritionLine}
                  {siteZone}
                />
              {/key}
              <EntryLabels
                {patientId}
                kind="nutrition-assessments"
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
                    form = nutritionFormOf(s.record);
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
                    {#if changing}{@render fields("nu-change")}{/if}
                    <label for="nu-why">
                      {changing ? TEXT.plWhy : TEXT.rfErrorWhy}
                    </label>
                    <input
                      id="nu-why"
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
        <button
          type="button"
          aria-expanded={criteriaOpen}
          onclick={() => {
            criteriaOpen = !criteriaOpen;
            criteria = null;
            if (criteriaOpen) void readCriteria();
          }}
        >
          {TEXT.nuSays}
        </button>
        {#if criteriaOpen}
          {#if criteriaProblem}
            <p role="status"><strong>{criteriaProblem}</strong></p>
          {:else if !criteria}
            <p role="status">{TEXT.loading}</p>
          {:else}
            <p role="note">
              {TEXT.nuNotDiagnosis}
              {#if !criteria.source.reviewed_by}
                <strong>{TEXT.vxNotReviewed}</strong>
              {/if}
            </p>
            <p lang="en">
              {criteria.source.title}, {ltr(criteria.source.url)}, {ltr(
                criteria.source.read_on,
              )}. {criteria.source.licence}
            </p>
          {/if}
        {/if}
      {/if}
    {:else if unseen}
      <WriteUnseen />
    {/if}
    {#if (loaded || unseen) && !changing && !marking}
      <h3>{TEXT.nuRecord}</h3>
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void busy.run(record);
        }}
      >
        {@render fields("nu")}
        <button type="submit" disabled={busy.on}>{TEXT.nuRecord}</button>
      </form>
    {/if}
    <Said bind:message />
  </section>
{/if}

<script lang="ts">
  import { Busy } from "#lib/busy.svelte.js";
  import { page } from "$app/state";
  import { commonProblem } from "#lib/api.js";
  import { conflictList } from "#lib/conflicts.js";
  import { comparePatients, type MatchResult } from "#lib/patient.js";
  import { DEFAULT_LOCALE } from "#lib/locales.js";
  import { TEXT } from "#lib/i18n.js";

  const locale = $derived(page.data.locale ?? DEFAULT_LOCALE);

  let a = $state({ family: "", given: "", birth: "" });
  let b = $state({ family: "", given: "", birth: "" });
  let result = $state<MatchResult | null>(null);
  let failed = $state(false);
  let refused = $state<ReturnType<typeof commonProblem>>(null);

  const patient = (p: { family: string; given: string; birth: string }) => ({
    names: [{ family: p.family || null, given: p.given ? [p.given] : [] }],
    birth_date: p.birth || null,
  });

  // As on patient search, an edit frees the new inputs for submission.
  // The previous request can finish but cannot answer for this pair.
  let busy = $state.raw(new Busy());

  function clearAnswer() {
    result = null;
    failed = false;
    refused = null;
  }

  function edited() {
    if (busy.on) busy = new Busy();
    clearAnswer();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    await busy.run(compareNow);
  }

  async function compareNow() {
    clearAnswer();
    const mine = busy;
    const res = await comparePatients(patient(a), patient(b));
    if (mine !== busy) return;
    if (res.status === 401 || res.status === 403)
      refused = commonProblem(res.status, res.body);
    else if (res.status !== 200 || !res.body) failed = true;
    else result = res.body;
  }
</script>

<svelte:head><title>{TEXT.compareTitle}</title></svelte:head>

<h1>{TEXT.compareTitle}</h1>

<form onsubmit={submit} oninput={edited}>
  <div class="pair">
    {#each [{ id: "a", label: TEXT.patientA, model: a }, { id: "b", label: TEXT.patientB, model: b }] as p (p.id)}
      <fieldset>
        <legend>{p.label}</legend>
        <label for="{p.id}-family">{TEXT.family}</label>
        <input
          id="{p.id}-family"
          bind:value={p.model.family}
          autocomplete="off"
        />
        <label for="{p.id}-given">{TEXT.given}</label>
        <input
          id="{p.id}-given"
          bind:value={p.model.given}
          autocomplete="off"
        />
        <label for="{p.id}-birth">{TEXT.birthDate}</label>
        <input
          id="{p.id}-birth"
          bind:value={p.model.birth}
          autocomplete="off"
          inputmode="numeric"
        />
      </fieldset>
    {/each}
  </div>
  <button type="submit" disabled={busy.on}>{TEXT.compare}</button>
</form>

{#if refused}
  <p role="alert">{TEXT[refused]}</p>
{/if}

{#if failed}
  <p role="alert">{TEXT.compareFailed}</p>
{/if}

{#if result}
  <section aria-live="polite">
    <h2>{TEXT.decision}: {TEXT.decisions[result.decision]}</h2>
    <p>{TEXT.score}: {result.score.toFixed(2)}</p>
    {#if result.deterministic}<p>{result.deterministic}</p>{/if}
    {#if result.conflicts.length}
      <h3>{TEXT.conflicts}</h3>
      <ul>
        {#each conflictList(result.conflicts, result.conflict_codes, locale) as c, i (i)}<li>
            {c}
          </li>{/each}
      </ul>
    {/if}
    <!-- The roles are kept when the layout is not a table (XP-2, `app.css`). -->
    <!-- svelte-ignore a11y_no_redundant_roles -->
    <table class="stack" role="table">
      <thead role="rowgroup">
        <tr role="row">
          <th scope="col" role="columnheader">{TEXT.field}</th><th
            scope="col"
            role="columnheader"
          >
            {TEXT.similarity}
          </th><th scope="col" role="columnheader"></th>
        </tr>
      </thead>
      <tbody role="rowgroup">
        {#each result.fields as f (f.field)}
          <tr role="row">
            <td role="cell" data-label={TEXT.field}>{f.field}</td>
            <td role="cell" data-label={TEXT.similarity}>
              {f.similarity?.toFixed(2) ?? TEXT.notAvailable}
            </td>
            <td role="cell">{f.note}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}

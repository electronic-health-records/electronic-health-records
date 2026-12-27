<script lang="ts">
  import NationalNumbers from "#lib/NationalNumbers.svelte";
  import { Busy } from "#lib/busy.svelte.js";
  import { page } from "$app/state";
  import { commonProblem, part, reasonsIn } from "#lib/api.js";
  import { patientProblemList } from "#lib/conflicts.js";
  import { DEFAULT_LOCALE, localizePath } from "#lib/locales.js";
  import PatientFields from "#lib/PatientFields.svelte";
  import {
    birthMark,
    givenText,
    goesByText,
    emptyForm,
    nationalNumbers,
    patientToForm,
    searchPatients,
    searchQuery,
    type Stored,
  } from "#lib/patient.js";
  import { ltr, TEXT } from "#lib/i18n.js";
  import { anything } from "#lib/shape.js";

  const locale = $derived(page.data.locale ?? DEFAULT_LOCALE);
  let form = $state(emptyForm());
  let found = $state<Stored[] | null>(null);
  // The next page, when the API says more may follow (`Link: rel="next"`). The API fills each page past patients whose
  // refusal of disclosure hides them, so a short page says nothing about who is hidden.
  let next = $state<string | null>(null);
  let message = $state<string | null>(null);
  // Why the next page did not come, said beside the button that asked for it: the top of a long list is out of sight.
  let moreFailed = $state<string | null>(null);
  // Whether what is shown was narrowed by a given name: nobody found is then not nobody here (GN-3, H-002).
  let narrowed = $state(false);
  // A record that the search names exactly exists and cannot be shown (FH-15): "no patient matches" would be untrue.
  let leftOut = $state(false);

  // One request at a time for these terms. After an edit a new search can start
  // immediately, and an older reply belongs to a different Busy instance.
  let busy = $state.raw(new Busy());

  function clearResults() {
    found = null;
    next = null;
    message = null;
    moreFailed = null;
    leftOut = false;
    narrowed = false;
  }

  function edited() {
    if (busy.on) busy = new Busy();
    clearResults();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    await busy.run(searchNow);
  }

  async function searchNow() {
    // Dropping just the next link would turn an incomplete empty page into "no matches".
    clearResults();
    const query = searchQuery(form);
    if (!query) {
      // A given name alone is something entered, and not enough.
      message = form.given.trim() ? TEXT.searchHint : TEXT.searchNothing;
      return;
    }
    const byGiven = new URLSearchParams(query).has("given");
    const mine = busy;
    const res = await searchPatients(`/api/patients?${query}`);
    if (mine !== busy) return;
    const problem = commonProblem(res.status, res.body);
    if (problem) {
      // "Nobody found" and "could not look" lead to different acts: the second must not end in a new record (H-002).
      message = problem === "error" ? TEXT.searchFailed : TEXT[problem];
    } else if (res.status === 200) {
      found = res.body.results;
      leftOut = res.body.not_viewable === true;
      narrowed = byGiven;
      next = res.next ?? null;
    } else {
      // A birth date that cannot be read is refused (ERV-20): say why, beside that it does not mean nobody.
      const reasons = patientProblemList(
        reasonsIn(res.body) ?? [],
        part(res.body, "error_codes", anything),
        locale,
      );
      message = [TEXT.searchFailed, ...reasons].join(" ");
    }
  }

  async function more() {
    await busy.run(moreNow);
  }

  // The next page is added below the ones shown. A failure leaves them, and says so.
  async function moreNow() {
    if (!next || !found) return;
    moreFailed = null;
    const mine = busy;
    const res = await searchPatients(next);
    if (mine !== busy) return;
    const problem = commonProblem(res.status, res.body);
    // A list that stopped short is a search that did not finish: not finding someone in it means nothing (H-002).
    if (problem)
      moreFailed = problem === "error" ? TEXT.searchFailed : TEXT[problem];
    else if (res.status === 200) {
      const shown = new Set(found.map((s) => s.id));
      found = [...found, ...res.body.results.filter((s) => !shown.has(s.id))];
      leftOut ||= res.body.not_viewable === true;
      next = res.next ?? null;
    } else moreFailed = TEXT.searchFailed;
  }

  const label = (s: Stored) => {
    const f = patientToForm(s.patient);
    return (
      [f.family, givenText(s.patient)].filter(Boolean).join(", ") ||
      TEXT.notAvailable
    );
  };
</script>

<svelte:head><title>{TEXT.searchTitle}</title></svelte:head>

<h1>{TEXT.searchTitle}</h1>
<p>{TEXT.searchHint}</p>

<form onsubmit={submit} oninput={edited}>
  <PatientFields
    bind:form
    prefix="s"
    only={["family", "given", "birthDate", "nationalNumber"]}
    givenHint={TEXT.names.narrows}
  />
  <button type="submit" disabled={busy.on}>{TEXT.search}</button>
</form>
<p>
  <a href={localizePath("/patients/new", locale)}>{TEXT.registerLink}</a> ·
  <a href={localizePath("/patients/compare", locale)}>{TEXT.compareTitle}</a>
</p>
<p><a href={localizePath("/patients/add", locale)}>{TEXT.auLink}</a></p>

{#if message}
  <p role="alert">{message}</p>
{/if}

{#if found}
  <section aria-live="polite">
    <h2>{TEXT.results}</h2>
    <!-- A page can be empty with more to follow, so nothing is said to be absent while there is a next page (CQ-49). -->
    {#if leftOut}
      <p><strong>{TEXT.searchLeftOut}</strong></p>
    {/if}
    {#if found.length === 0 && !next && !leftOut}
      <p>{TEXT.noResults}</p>
      {#if narrowed}<p>{TEXT.names.narrows}</p>{/if}
    {:else if found.length > 0}
      <!-- The roles are kept when the layout is not a table (XP-2, `app.css`). -->
      <!-- svelte-ignore a11y_no_redundant_roles -->
      <table class="stack" role="table">
        <thead role="rowgroup">
          <tr role="row">
            <th scope="col" role="columnheader">
              {TEXT.family} / {TEXT.given}
            </th>
            <th scope="col" role="columnheader">{TEXT.birthDate}</th>
            <th scope="col" role="columnheader">{TEXT.nationalNumber}</th>
            <th scope="col" role="columnheader"></th>
          </tr>
        </thead>
        <tbody role="rowgroup">
          {#each found as s (s.id)}
            {const f = $derived(patientToForm(s.patient))}
            <tr role="row">
              <td role="cell" data-label={`${TEXT.family} / ${TEXT.given}`}>
                {label(s)}
                {#if f.temporaryIdentity}
                  <strong>({TEXT.temporaryIdentity})</strong>
                {/if}
                {#if goesByText(s.patient)}
                  <strong>
                    ({TEXT.names.goesBy}: <bdi>{goesByText(s.patient)}</bdi>)
                  </strong>
                {/if}
                {#if birthMark(s.patient)}
                  <strong>({birthMark(s.patient)})</strong>
                {/if}
              </td>
              <td role="cell" data-label={TEXT.birthDate}>
                {ltr(f.birthDate) || TEXT.notAvailable}
              </td>
              <td role="cell" data-label={TEXT.nationalNumber}>
                {#if nationalNumbers(s.patient).length > 0}<NationalNumbers
                    patient={s.patient}
                  />{:else}{TEXT.notAvailable}{/if}
              </td>
              <td role="cell">
                <a href={localizePath(`/patients/${s.id}`, locale)}>
                  {TEXT.open}<span class="sr-only"> {label(s)}</span>
                </a>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#if next}
      <p>{TEXT.resultsCapped}</p>
      <button type="button" onclick={more} disabled={busy.on}>
        {TEXT.searchMore}
      </button>
      {#if moreFailed}
        <p role="alert">{moreFailed}</p>
      {/if}
    {/if}
  </section>
{/if}

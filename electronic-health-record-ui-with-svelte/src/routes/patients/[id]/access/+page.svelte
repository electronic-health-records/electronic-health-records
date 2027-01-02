<script lang="ts">
  import { untrack } from "svelte";
  import { Busy } from "#lib/busy.svelte.js";
  import { page } from "$app/state";
  import { call, commonProblem, notViewable } from "#lib/api.js";
  import { handle } from "#lib/answers.js";
  import { newIdempotencyKey } from "#lib/idempotency.js";
  import { loadAdjustments, type AdjustmentLoad } from "#lib/adjustments.js";
  import { loadAllergies, type AllergyLoad } from "#lib/allergies.js";
  import { loadDeath, type DeathLoad } from "#lib/death.js";
  import PatientBanner from "#lib/PatientBanner.svelte";
  import { readPatient, type Stored } from "#lib/patient.js";
  import {
    consentStanding,
    describeConsent,
    describeProxy,
    emptyConsentForm,
    periodZone,
    timeZones,
    zoneMissing,
    formToConsent,
    LABELS,
    PROXY_BASES,
    PROXY_SCOPES,
    proxyTerms,
    PURPOSES,
    refusesDisclosure,
    RELATIONSHIP_KINDS,
    relationshipRecord,
    relationshipStanding,
    RESOURCES,
    ROLES,
    loadConsents as readConsents,
    loadRelationships,
    type ProxyBasis,
    type ProxyScope,
    type RelationshipKind,
    type StoredConsent,
    type StoredRelationship,
  } from "#lib/access.js";
  import { DEFAULT_LOCALE, localizePath } from "#lib/locales.js";
  import { drillTitle } from "#lib/drill.js";
  import { loadRefusals, type RefusalLoad } from "#lib/treatment-refusals.js";
  import { ltr, TEXT } from "#lib/i18n.js";
  import Said from "#lib/Said.svelte";

  const con = new Busy();
  const rel = new Busy();
  const locale = $derived(page.data.locale ?? DEFAULT_LOCALE);
  const id = $derived(page.params.id ?? "");

  let stored = $state<Stored | null>(null);
  // The banner's lists: with none given it would say for ever that it is still looking (AD-20).
  let allergies = $state<AllergyLoad | null>(null);
  let death = $state<DeathLoad | null>(null);
  let adjustments = $state<AdjustmentLoad | null>(null);
  let refusals = $state<RefusalLoad | null>(null);
  // Nothing is changed for a patient who is not known (AD-20). One whose identity is withheld (403) may be the one who
  // refused it, and the refusal must still be withdrawable here: then the reader says that they have checked who it is.
  let whoStatus = $state<number | null>(null);
  // Their record exists and cannot be viewed, for legal reasons (OQ-FH2).
  let whoClosed = $state(false);
  let whoChecked = $state(false);
  const mayChange = $derived(
    stored !== null || (whoStatus === 403 && whoChecked),
  );
  // The change to an entry that is being asked about, and the reason for it: never the one typed for a new entry.
  let changing = $state<{
    id: string;
    to: "ended" | "inactive" | "entered-in-error";
  } | null>(null);
  let changeWhy = $state("");
  function ask(id: string, to: NonNullable<typeof changing>["to"]) {
    changing = { id, to };
    changeWhy = "";
  }
  let rels = $state<StoredRelationship[] | null>(null);
  let relMessage = $state<string | null>(null);
  // One key per create; a new one after each success (OF-1).
  let relKey = newIdempotencyKey();
  let consentKey = newIdempotencyKey();
  let consents = $state<StoredConsent[] | null>(null);
  let consentMessage = $state<string | null>(null);
  let patientTicket = 0;
  let relTicket = 0;
  let consentTicket = 0;

  let subject = $state("");
  let kind = $state<RelationshipKind>("care-team");
  let relStart = $state("");
  let relEnd = $state("");
  let relZone = $state("");
  let relWhy = $state("");
  let basis = $state<ProxyBasis>("parental-responsibility");
  let proxyScopes = $state<ProxyScope[]>([]);
  let lastDay = $state("");
  let cform = $state(emptyConsentForm());
  let consentWhy = $state("");
  const zones = $derived(timeZones(stored?.site_time_zone));

  async function loadPatient() {
    const forId = id;
    const mine = ++patientTicket;
    const res = await readPatient(forId);
    if (forId !== id || mine !== patientTicket) return;
    whoStatus = res.status;
    whoClosed = notViewable(res.status, res.body);
    stored = res.status === 200 ? res.body : null;
    if (!stored) return;
    const all = await Promise.all([
      loadAllergies(forId),
      loadDeath(forId),
      loadAdjustments(forId),
      loadRefusals(forId),
    ]);
    if (forId !== id || mine !== patientTicket) return;
    [allergies, death, adjustments, refusals] = all;
  }

  async function loadRels() {
    const forId = id;
    const mine = ++relTicket;
    const res = await loadRelationships(forId);
    if (forId !== id || mine !== relTicket) return;
    const problem = commonProblem(res.status, res.body);
    if (problem) {
      rels = null;
      relMessage = TEXT[problem];
    } else if (res.status === 200) {
      rels = res.body.relationships;
    } else relMessage = res.status === 404 ? TEXT.notFound : TEXT.error;
  }

  async function loadConsents() {
    const forId = id;
    const mine = ++consentTicket;
    const res = await readConsents(forId);
    if (forId !== id || mine !== consentTicket) return;
    const problem = commonProblem(res.status, res.body);
    if (problem) {
      consents = null;
      // Only this part is closed; the rest of the record may be open (FH-14).
      consentMessage =
        TEXT[problem === "notViewable" ? "partNotViewable" : problem];
    } else if (res.status === 200) {
      consents = res.body.consents;
    } else consentMessage = res.status === 404 ? TEXT.notFound : TEXT.error;
  }

  $effect(() => {
    void id;
    untrack(() => {
      stored = null;
      allergies = death = adjustments = refusals = null;
      whoStatus = null;
      whoChecked = false;
      changing = null;
      changeWhy = "";
      rels = null;
      consents = null;
      relMessage = null;
      consentMessage = null;
      subject = relStart = relEnd = relZone = relWhy = lastDay = "";
      consentWhy = "";
      proxyScopes = [];
      cform = emptyConsentForm();
      relKey = newIdempotencyKey();
      consentKey = newIdempotencyKey();
      void loadPatient();
      void loadRels();
      void loadConsents();
    });
  });

  /** Show what a write answered, and reload the list it changed. */
  async function settle(
    res: { status: number; body: unknown },
    set: (m: string | null) => void,
    reload: () => Promise<void>,
  ) {
    await handle(res, set, {
      ok: { say: TEXT.accessSaved, then: reload },
      conflict: { say: TEXT.accessChanged, then: reload },
    });
  }

  async function addRelationship(event: SubmitEvent) {
    event.preventDefault();
    if (!mayChange) return;
    await rel.run(() => addRelationshipNow());
  }

  async function addRelationshipNow() {
    relMessage = null;
    const last = kind === "proxy" ? lastDay : "";
    if (zoneMissing(relZone, relStart, relEnd, last)) {
      relMessage = TEXT.periodZoneNeeded;
      return;
    }
    const res = await call(
      "POST",
      `/api/patients/${id}/relationships`,
      {
        relationship: relationshipRecord(
          subject,
          kind,
          relStart,
          relEnd,
          relZone,
          proxyTerms(basis, proxyScopes, lastDay, relZone),
        ),
        reason: relWhy.trim() || undefined,
      },
      undefined,
      { idempotencyKey: relKey },
    );
    if (res.status === 201) {
      relKey = newIdempotencyKey();
      subject = relStart = relEnd = relZone = relWhy = lastDay = "";
      proxyScopes = [];
    }
    await settle(res, (m) => (relMessage = m), loadRels);
  }

  async function endRelationship(r: StoredRelationship) {
    await rel.run(() => endRelationshipNow(r));
  }

  async function endRelationshipNow(r: StoredRelationship) {
    relMessage = null;
    await settle(
      await call("PUT", `/api/patients/${id}/relationships/${r.id}`, {
        relationship: { ...r.relationship, status: "ended" },
        expected_version: r.version,
        reason: changeWhy.trim() || undefined,
      }),
      (m) => (relMessage = m),
      reloadAfterChange(r.id, loadRels),
    );
  }

  /** The question goes with the version it was asked about, once that has been changed or found changed. */
  const reloadAfterChange =
    (entry: string, reload: () => Promise<void>) => () => {
      // Another entry may have been asked about while this one was sent.
      if (changing?.id === entry) {
        changing = null;
        changeWhy = "";
      }
      return reload();
    };

  async function addConsent(event: SubmitEvent) {
    event.preventDefault();
    if (!mayChange) return;
    await con.run(() => addConsentNow());
  }

  async function addConsentNow() {
    consentMessage = null;
    if (
      !cform.nationalOptOut &&
      zoneMissing(cform.zone, cform.start, cform.end)
    ) {
      consentMessage = TEXT.periodZoneNeeded;
      return;
    }
    const res = await call(
      "POST",
      `/api/patients/${id}/consents`,
      { consent: formToConsent(cform), reason: consentWhy.trim() || undefined },
      undefined,
      { idempotencyKey: consentKey },
    );
    if (res.status === 201) {
      consentKey = newIdempotencyKey();
      cform = emptyConsentForm();
      consentWhy = "";
    }
    await settle(res, (m) => (consentMessage = m), loadConsents);
  }

  /** The patient has now been told what their refusal does not stop (DR-13): the refusal itself stays as it is. */
  async function told(c: StoredConsent) {
    if (!mayChange) return;
    await con.run(async () => {
      consentMessage = null;
      const res = await call(
        "PUT",
        `/api/patients/${c.patient_id}/consents/${c.id}`,
        {
          consent: { ...c.consent, writing_explained: "yes" },
          expected_version: c.version,
        },
      );
      await settle(res, (m) => (consentMessage = m), loadConsents);
    });
  }

  async function changeConsent(
    c: StoredConsent,
    status: "inactive" | "entered-in-error",
  ) {
    await con.run(() => changeConsentNow(c, status));
  }

  async function changeConsentNow(
    c: StoredConsent,
    status: "inactive" | "entered-in-error",
  ) {
    consentMessage = null;
    if (status === "entered-in-error" && !changeWhy.trim()) {
      consentMessage = TEXT.vitalMarkErrorReasonNeeded;
      return;
    }
    await settle(
      await call("PUT", `/api/patients/${c.patient_id}/consents/${c.id}`, {
        consent: { ...c.consent, status },
        expected_version: c.version,
        reason: changeWhy.trim() || undefined,
      }),
      (m) => (consentMessage = m),
      reloadAfterChange(c.id, loadConsents),
    );
  }

  const choices = $derived([
    [TEXT.consentRoles, ROLES, "actors"],
    [TEXT.consentPurposes, PURPOSES, "purposes"],
    [TEXT.consentResources, RESOURCES, "resources"],
    [TEXT.consentLabels, LABELS, "labels"],
  ] as const);

  function toggle(
    field: "actors" | "purposes" | "resources" | "labels",
    value: string,
    on: boolean,
  ) {
    const now = cform[field];
    cform[field] = on ? [...now, value] : now.filter((v) => v !== value);
  }
</script>

<svelte:head>
  <title>{drillTitle(TEXT.accessTitle, stored?.drill)}</title>
</svelte:head>

<!-- Nothing is chosen for the person: whose day it is decides when a refusal starts (EAD-9). -->
{#snippet zonePicker(
  zoneId: string,
  get: () => string,
  set: (z: string) => void,
)}
  <label for={zoneId}>{TEXT.periodZone}</label>
  <select id={zoneId} bind:value={get, set}>
    <option value="">{TEXT.raiseChoose}</option>
    {#each zones as z (z)}
      <option value={z}>{z}</option>
    {/each}
  </select>
{/snippet}

<h1>{TEXT.accessTitle}</h1>
<p>
  <a href={localizePath(`/patients/${id}`, locale)}>{TEXT.accessBack}</a>
</p>
{#if stored}
  <PatientBanner {stored} {allergies} {death} {adjustments} {refusals} />
{:else if whoStatus === 403}
  <div role="alert">
    {#if whoClosed}<p>{TEXT.notViewable}</p>{/if}
    <p>{TEXT.accessWhoWithheld.replace("{id}", ltr(id))}</p>
  </div>
  <label>
    <input id="access-who-checked" type="checkbox" bind:checked={whoChecked} />
    {TEXT.accessWhoChecked}
  </label>
{:else if whoStatus !== null}
  <div role="alert">
    <p>{TEXT.accessWhoFailed}</p>
    <button type="button" onclick={() => void loadPatient()}>
      {TEXT.dataReadAgain}
    </button>
  </div>
{/if}

{#snippet question(on: boolean, confirm: () => void)}
  {const mistake = $derived(changing?.to === "entered-in-error")}
  <strong>
    {mistake
      ? TEXT.consentMistake
      : changing?.to === "ended"
        ? TEXT.relEnd_
        : TEXT.consentWithdraw}
  </strong>
  <label for="change-why">
    {mistake ? TEXT.vitalMarkErrorWhy : TEXT.accessChangeWhy}
  </label>
  <input
    id="change-why"
    bind:value={changeWhy}
    autocomplete="off"
    {@attach (e) => e.focus()}
  />
  <button type="button" disabled={on || !mayChange} onclick={confirm}>
    {TEXT.deathConfirm}
  </button>
  <button
    disabled={con.on || rel.on}
    type="button"
    onclick={() => (changing = null)}
  >
    {TEXT.vitalMarkErrorCancel}
  </button>
{/snippet}
<p>{TEXT.accessIntro}</p>

<section aria-labelledby="rel-h">
  <h2 id="rel-h">{TEXT.relTitle}</h2>
  {#if rels !== null}
    {#if rels.length === 0}
      <p>{TEXT.relNone}</p>
    {:else}
      <ul>
        {#each rels as r (r.id)}
          <li>
            <strong>{TEXT.relKinds[r.relationship.kind]}</strong>
            · <code>{r.relationship.subject}</code>
            · {r.relationship.status === "active"
              ? TEXT.standings[relationshipStanding(r.relationship)]
              : TEXT.relEnded}
            {#if r.relationship.period?.start || r.relationship.period?.end}
              · {ltr(r.relationship.period.start ?? "…")} – {ltr(
                r.relationship.period.end ?? "…",
              )}
              {ltr(periodZone(r.relationship.period))}
            {/if}
            {#if r.relationship.kind === "proxy"}
              · {describeProxy(r.relationship.proxy, r.relationship.period)}
            {/if}
            {#if changing?.id === r.id}
              {@render question(rel.on, () => void endRelationship(r))}
            {:else if r.relationship.status === "active"}
              <button
                disabled={rel.on || !mayChange}
                type="button"
                onclick={() => ask(r.id, "ended")}
              >
                {TEXT.relEnd_}
              </button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    <form onsubmit={addRelationship}>
      <label for="r-subject">{TEXT.relSubject}</label>
      <input id="r-subject" bind:value={subject} required autocomplete="off" />
      <label for="r-kind">{TEXT.relKind}</label>
      <select id="r-kind" bind:value={kind}>
        {#each RELATIONSHIP_KINDS as k (k)}
          <option value={k}>{TEXT.relKinds[k]}</option>
        {/each}
      </select>
      {#if kind === "proxy"}
        <label for="r-basis">{TEXT.proxyBasis}</label>
        <select id="r-basis" bind:value={basis}>
          {#each PROXY_BASES as b (b)}
            <option value={b}>{TEXT.proxyBases[b]}</option>
          {/each}
        </select>
        <fieldset>
          <legend>{TEXT.proxyScopesLegend}</legend>
          {#each PROXY_SCOPES as s (s)}
            <label>
              <input
                id="proxy-scope-{s}"
                type="checkbox"
                checked={proxyScopes.includes(s)}
                onchange={(e) =>
                  (proxyScopes = e.currentTarget.checked
                    ? [...proxyScopes, s]
                    : proxyScopes.filter((v) => v !== s))}
              />
              {TEXT.proxyScopes[s]}
            </label>
          {/each}
        </fieldset>
        <label for="r-last">{TEXT.proxyLastDay}</label>
        <input id="r-last" bind:value={lastDay} autocomplete="off" />
      {/if}
      <label for="r-start">{TEXT.relStart}</label>
      <input id="r-start" bind:value={relStart} autocomplete="off" />
      <label for="r-end">{TEXT.relEnd}</label>
      <input id="r-end" bind:value={relEnd} autocomplete="off" />
      {@render zonePicker(
        "r-zone",
        () => relZone,
        (z) => (relZone = z),
      )}
      <label for="r-why">{TEXT.relWhy}</label>
      <!-- The service refuses a patient or proxy link that does not say how identity was checked (CQ-68). -->
      <input
        id="r-why"
        bind:value={relWhy}
        required={kind === "self" || kind === "proxy"}
        autocomplete="off"
      />
      <button disabled={rel.on || !mayChange} type="submit">
        {TEXT.relAdd}
      </button>
    </form>
  {/if}
  <Said bind:message={relMessage} />
</section>

<section aria-labelledby="consent-h">
  <h2 id="consent-h">{TEXT.consentTitle}</h2>
  {#if consents !== null}
    {#if consents.length === 0}
      <p>{TEXT.consentNone}</p>
    {:else}
      <ul>
        {#each consents as c (c.id)}
          <li>
            <strong>
              {c.consent.status === "active"
                ? TEXT.standings[consentStanding(c.consent)]
                : TEXT.consentStatuses[c.consent.status]}
            </strong>
            · {describeConsent(c.consent)}
            {#if c.from_merged_record}({TEXT.refusalFromMerged}){/if}
            {#if refusesDisclosure(c.consent) && c.consent.writing_explained !== "yes"}
              <p>{TEXT.consentNotTold}</p>
              <button
                disabled={con.on || !mayChange}
                type="button"
                onclick={() => void told(c)}
              >
                {TEXT.consentToldNow}
              </button>
            {/if}
            {#if changing?.id === c.id}
              {const to = $derived(changing.to)}
              {@render question(con.on, () => {
                if (to !== "ended") void changeConsent(c, to);
              })}
            {:else}
              {#if c.consent.status === "active"}
                <button
                  disabled={con.on || !mayChange}
                  type="button"
                  onclick={() => ask(c.id, "inactive")}
                >
                  {TEXT.consentWithdraw}
                </button>
              {/if}
              {#if c.consent.status !== "entered-in-error"}
                <button
                  disabled={con.on || !mayChange}
                  type="button"
                  onclick={() => ask(c.id, "entered-in-error")}
                >
                  {TEXT.consentMistake}
                </button>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    <form onsubmit={addConsent}>
      <label>
        <input
          id="consent-opt-out"
          type="checkbox"
          bind:checked={cform.nationalOptOut}
        />
        {TEXT.consentOptOutBox}
      </label>
      {#if !cform.nationalOptOut}
        <label for="c-effect">{TEXT.consentEffect}</label>
        <select id="c-effect" bind:value={cform.effect}>
          <option value="deny">{TEXT.consentDeny}</option>
          <option value="permit">{TEXT.consentPermit}</option>
        </select>
        {#each choices as [legend, values, field] (field)}
          <fieldset>
            <legend>{legend}</legend>
            {#each values as v (v)}
              <label>
                <input
                  id="consent-{field}-{v}"
                  type="checkbox"
                  checked={cform[field].includes(v)}
                  onchange={(e) => toggle(field, v, e.currentTarget.checked)}
                />
                {v}
              </label>
            {/each}
          </fieldset>
        {/each}
        <label for="c-start">{TEXT.consentFrom}</label>
        <input id="c-start" bind:value={cform.start} autocomplete="off" />
        <label for="c-end">{TEXT.consentUntil}</label>
        <input id="c-end" bind:value={cform.end} autocomplete="off" />
        {@render zonePicker(
          "c-zone",
          () => cform.zone,
          (z) => (cform.zone = z),
        )}
        {#if cform.effect === "deny"}
          <p id="c-tell">{TEXT.consentTell}</p>
          <label for="c-told">{TEXT.consentToldAsk}</label>
          <select
            id="c-told"
            aria-describedby="c-tell"
            required
            bind:value={cform.told}
          >
            <option value="">{TEXT.raiseChoose}</option>
            <option value="yes">{TEXT.emKnown.yes}</option>
            <option value="no">{TEXT.emKnown.no}</option>
          </select>
        {/if}
      {/if}
      <label for="c-why">{TEXT.consentWhy}</label>
      <input id="c-why" bind:value={consentWhy} autocomplete="off" />
      <button disabled={con.on || !mayChange} type="submit">
        {TEXT.consentAdd}
      </button>
    </form>
  {/if}
  <Said bind:message={consentMessage} />
</section>

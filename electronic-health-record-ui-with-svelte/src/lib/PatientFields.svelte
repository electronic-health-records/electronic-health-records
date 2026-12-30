<script lang="ts">
  import { TEXT } from "#lib/i18n.js";
  import {
    BIRTH_KINDS,
    birthOrders,
    nameChoices,
    SEXES,
    type PatientForm,
  } from "#lib/patient.js";

  // The identity fields shared by search and register; an edit has its own form (IdentityEditor). `prefix` keeps the element ids
  // unique when a page shows two of these.
  let {
    form = $bindable(),
    prefix,
    only = undefined,
    givenHint = TEXT.givenHint,
  }: {
    form: PatientForm;
    prefix: string;
    only?: (keyof PatientForm)[];
    givenHint?: string;
  } = $props();
  const show = (f: keyof PatientForm) => !only || only.includes(f);
  const choices = $derived(nameChoices(form));
</script>

{#if show("family")}
  <label for="{prefix}-family">{TEXT.family}</label>
  <input id="{prefix}-family" bind:value={form.family} autocomplete="off" />
{/if}
{#if show("given") && show("middle")}
  <label for="{prefix}-given">{TEXT.names.first}</label>
  <input id="{prefix}-given" bind:value={form.given} autocomplete="off" />
  <label for="{prefix}-middle">{TEXT.names.middle}</label>
  <input
    id="{prefix}-middle"
    bind:value={form.middle}
    oninput={() => {
      if (form.middle.trim()) form.noMiddleName = false;
    }}
    autocomplete="off"
    aria-describedby="{prefix}-middle-hint"
  />
  <small id="{prefix}-middle-hint">{TEXT.names.middleHint}</small>
  <label for="{prefix}-no-middle">
    <input
      id="{prefix}-no-middle"
      type="checkbox"
      bind:checked={form.noMiddleName}
      onchange={() => {
        if (form.noMiddleName) form.middle = "";
      }}
    />
    {TEXT.names.noMiddleName}
  </label>
  {#if choices.length > 1}
    <label for="{prefix}-goes-by">{TEXT.names.goesBy}</label>
    <select
      id="{prefix}-goes-by"
      bind:value={form.goesBy}
      aria-describedby="{prefix}-goes-by-hint"
    >
      <option value="">{TEXT.births.unset}</option>
      {#each choices as n (n)}<option value={n}>{n}</option>{/each}
    </select>
    <small id="{prefix}-goes-by-hint">{TEXT.names.goesByHint}</small>
  {/if}
{:else if show("given")}
  <label for="{prefix}-given">{TEXT.given}</label>
  <input
    id="{prefix}-given"
    bind:value={form.given}
    autocomplete="off"
    aria-describedby="{prefix}-given-hint"
  />
  <small id="{prefix}-given-hint">{givenHint}</small>
{/if}
{#if show("birthDate")}
  <label for="{prefix}-birth">{TEXT.birthDate}</label>
  <input
    id="{prefix}-birth"
    bind:value={form.birthDate}
    autocomplete="off"
    inputmode="numeric"
  />
{/if}
{#if show("sex")}
  <label for="{prefix}-sex">{TEXT.sex}</label>
  <select id="{prefix}-sex" bind:value={form.sex}>
    <option value="">{TEXT.sexUnset}</option>
    {#each SEXES as s (s)}<option value={s}>{TEXT.sexes[s]}</option>{/each}
  </select>
{/if}
{#if show("birthKind")}
  <label for="{prefix}-birth-kind">{TEXT.births.label}</label>
  <select
    id="{prefix}-birth-kind"
    bind:value={form.birthKind}
    onchange={() => (form.birthOrder = "")}
  >
    <option value="">{TEXT.births.unset}</option>
    {#each BIRTH_KINDS as k (k)}<option value={k}>
        {TEXT.births.kinds[k]}
      </option>{/each}
  </select>
  {#if birthOrders(form.birthKind).length > 0}
    <label for="{prefix}-birth-order">{TEXT.births.order}</label>
    <select id="{prefix}-birth-order" bind:value={form.birthOrder}>
      <option value="">{TEXT.births.unset}</option>
      {#each birthOrders(form.birthKind) as n (n)}<option value={n}>
          {n}
        </option>{/each}
    </select>
  {/if}
{/if}
{#if show("nationalNumber")}
  <label for="{prefix}-national-number">{TEXT.nationalNumber}</label>
  <input
    id="{prefix}-national-number"
    bind:value={form.nationalNumber}
    autocomplete="off"
    inputmode="numeric"
  />
{/if}
{#if show("postalCode")}
  <label for="{prefix}-postcode">{TEXT.postalCode}</label>
  <input
    id="{prefix}-postcode"
    bind:value={form.postalCode}
    autocomplete="off"
  />
{/if}
{#if show("temporaryIdentity")}
  <label for="{prefix}-temporary">
    <input
      id="{prefix}-temporary"
      type="checkbox"
      bind:checked={form.temporaryIdentity}
      aria-describedby="{prefix}-temporary-hint"
    />
    {TEXT.temporaryIdentity}
  </label>
  <small id="{prefix}-temporary-hint">{TEXT.temporaryIdentityHint}</small>
{/if}

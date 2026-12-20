<script lang="ts">
  import {
    Button,
    SummaryList,
    SummaryListItem,
  } from "@lilydesignsystem/svelte-headless";
  import { enhance } from "$app/forms";
  import { CURRENCIES, scaled } from "#lib/forms.ts";
  import Problems from "#lib/Problems.svelte";
  import SelectField from "#lib/SelectField.svelte";
  import TextField from "#lib/TextField.svelte";
  import type { PageProps } from "./$types.js";

  let { form }: PageProps = $props();

  const v = $derived<Record<string, string>>(form?.form ?? {});
  const errors = $derived<Record<string, string>>(
    (form && "errors" in form ? form.errors : undefined) ?? {},
  );
  const refusal = $derived(
    form && "refusal" in form ? form.refusal : undefined,
  );
  const measures = $derived(
    form && "measures" in form ? form.measures : undefined,
  );

  const fields = [
    ["sent", "Claims sent", "numeric"],
    ["accepted_first_time", "Claims accepted first time", "numeric"],
    ["owed", "Owed at the end of the period", "decimal"],
    ["charged", "Charged in the period", "decimal"],
    ["period_days", "Days in the period", "numeric"],
  ] as const;
</script>

<svelte:head>
  <title>Measures — Revenue cycle management</title>
</svelte:head>

<h1>Measures</h1>
<p>Work out two common measures of a billing department for one period.</p>

<Problems {errors} {refusal} />

<form
  class="form"
  method="POST"
  use:enhance={() =>
    ({ update }) =>
      update({ reset: false })}
>
  <div class="fields">
    {#each fields as [name, label, inputmode] (name)}
      <TextField
        {name}
        {label}
        {inputmode}
        value={v[name]}
        error={errors[name]}
      />
    {/each}
    <SelectField
      name="currency"
      label="Currency"
      value={v.currency ?? "GBP"}
      options={CURRENCIES.map((c) => [c, c] as const)}
      error={errors.currency}
    />
  </div>
  <p><Button type="submit">Work out the measures</Button></p>
</form>

<div role="status">
  {#if measures}
    <h2>Result</h2>
    <SummaryList label="Measures">
      <SummaryListItem term="Claims accepted first time">
        {measures.clean_claim_rate === null
          ? "No claims were sent, so there is no rate."
          : `${scaled(measures.clean_claim_rate, 2)}%`}
      </SummaryListItem>
      <SummaryListItem term="Days in receivables">
        {measures.days_in_receivables === null
          ? "Nothing was charged, so there is no figure."
          : `${scaled(measures.days_in_receivables, 1)} days`}
      </SummaryListItem>
    </SummaryList>
  {/if}
</div>

<script lang="ts">
  import {
    Button,
    Table,
    TableBody,
    TableHead,
    TableRow,
    TableTD,
    TableTH,
  } from "@lilydesignsystem/svelte-headless";
  import { enhance } from "$app/forms";
  import { CURRENCIES, money } from "#lib/forms.ts";
  import Problems from "#lib/Problems.svelte";
  import SelectField from "#lib/SelectField.svelte";
  import TextField from "#lib/TextField.svelte";
  import type { PageProps } from "./$types.js";

  let { data, form }: PageProps = $props();

  const v = $derived<Record<string, string>>(form?.form ?? {});
  const errors = $derived<Record<string, string>>(
    (form && "errors" in form ? form.errors : undefined) ?? {},
  );
  const refusal = $derived(
    form && "refusal" in form ? form.refusal : undefined,
  );
  const plan = $derived(form && "plan" in form ? form.plan : undefined);

  const day = new Intl.DateTimeFormat("en-GB", {
    dateStyle: "long",
    timeZone: "UTC",
  });
</script>

<svelte:head>
  <title>Payment plan — Revenue cycle management</title>
</svelte:head>

<h1>Payment plan</h1>
<p>
  Split a patient's balance into monthly instalments that add up to it exactly.
</p>

<Problems {errors} {refusal} />

<form
  class="form"
  method="POST"
  use:enhance={() =>
    ({ update }) =>
      update({ reset: false })}
>
  <div class="fields">
    <TextField
      name="balance"
      label="Balance"
      inputmode="decimal"
      value={v.balance}
      error={errors.balance}
    />
    <SelectField
      name="currency"
      label="Currency"
      value={v.currency ?? "GBP"}
      options={CURRENCIES.map((c) => [c, c] as const)}
      error={errors.currency}
    />
    <TextField
      name="count"
      label="Number of instalments"
      inputmode="numeric"
      value={v.count}
      error={errors.count}
    />
    <TextField
      name="first_due"
      label="First instalment due"
      type="date"
      value={v.first_due ?? data.today}
      error={errors.first_due}
    />
  </div>
  <p><Button type="submit">Work out the plan</Button></p>
</form>

<div role="status">
  {#if plan}
    <h2>Instalments</h2>
    <div class="scroll">
      <Table label="Instalments">
        <TableHead>
          <TableRow>
            <TableTH>Due</TableTH>
            <TableTH>Amount</TableTH>
          </TableRow>
        </TableHead>
        <TableBody>
          {#each plan.instalments as { due, amount } (due)}
            <TableRow>
              <TableTD>{day.format(new Date(`${due}T00:00:00Z`))}</TableTD>
              <TableTD>{money(amount)}</TableTD>
            </TableRow>
          {/each}
        </TableBody>
      </Table>
    </div>
  {/if}
</div>

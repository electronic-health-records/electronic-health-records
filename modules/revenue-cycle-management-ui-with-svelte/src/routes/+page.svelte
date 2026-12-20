<script lang="ts">
  import {
    Alert,
    Button,
    CheckboxInput,
    Fieldset,
    Label,
    StatusTag,
    Table,
    TableBody,
    TableHead,
    TableRow,
    TableTD,
    TableTH,
  } from "@lilydesignsystem/svelte-headless";
  import { enhance } from "$app/forms";
  import {
    COVER_STATUSES,
    CURRENCIES,
    LINES,
    SERVICE_CODES,
    finding,
    money,
  } from "#lib/forms.ts";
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
  const claim = $derived(form && "claim" in form ? form.claim : undefined);
</script>

<svelte:head>
  <title>Check a claim — Revenue cycle management</title>
</svelte:head>

<h1>Check a claim</h1>
<p>See what would stop a claim before it is sent to the payer.</p>

<Problems {errors} {refusal} />

{#if claim}
  <section aria-labelledby="result">
    <h2 id="result">Result</h2>
    <Alert role="status" type={claim.clean ? "success" : "warning"}>
      <p>
        {claim.clean
          ? "Nothing stops this claim. It is ready to send."
          : "This claim is not ready to send."}
        Its total is {money(claim.total)}.
      </p>
    </Alert>
    {#if claim.report.findings.length > 0}
      <div class="scroll">
        <Table label="What was found">
          <TableHead>
            <TableRow>
              <TableTH>Line</TableTH>
              <TableTH>Found</TableTH>
              <TableTH>Effect</TableTH>
            </TableRow>
          </TableHead>
          <TableBody>
            {#each claim.report.findings as { line_id, kind }, i (i)}
              {@const found = finding(kind)}
              <TableRow>
                <TableTD>{line_id ?? "Whole claim"}</TableTD>
                <TableTD>{found.text}</TableTD>
                <TableTD>
                  <StatusTag type={found.warns ? "warning" : "error"}>
                    {found.warns ? "Look at this" : "Stops the claim"}
                  </StatusTag>
                </TableTD>
              </TableRow>
            {/each}
          </TableBody>
        </Table>
      </div>
    {/if}
  </section>
{/if}

<form
  class="form"
  method="POST"
  use:enhance={() =>
    ({ update }) =>
      update({ reset: false })}
>
  <Fieldset legend="Claim">
    <div class="fields">
      <TextField
        name="claim"
        label="Claim reference"
        value={v.claim}
        error={errors.claim}
      />
      <TextField
        name="patient"
        label="Patient reference"
        description="A made-up reference, not a name or a number."
        value={v.patient}
        error={errors.patient}
      />
      <SelectField
        name="currency"
        label="Currency"
        value={v.currency ?? "GBP"}
        options={CURRENCIES.map((c) => [c, c] as const)}
        error={errors.currency}
      />
      <TextField
        name="on"
        label="Check on"
        type="date"
        value={v.on ?? data.today}
        error={errors.on}
      />
    </div>
  </Fieldset>

  <Fieldset legend="Cover">
    <div class="fields">
      <TextField
        name="insurer"
        label="Insurer"
        value={v.insurer}
        error={errors.insurer}
      />
      <SelectField
        name="cover_status"
        label="Status of the cover"
        value={v.cover_status ?? ""}
        options={COVER_STATUSES}
      />
      <TextField
        name="valid_from"
        label="First day"
        type="date"
        description="Leave blank if not known."
        value={v.valid_from}
      />
      <TextField
        name="valid_to"
        label="Last day"
        type="date"
        description="Leave blank if it has none."
        value={v.valid_to}
      />
    </div>
  </Fieldset>

  <Fieldset legend="The payer's rules">
    <p>
      <CheckboxInput
        id="diagnosis_required"
        name="diagnosis_required"
        value="yes"
        checked={v.diagnosis_required === "yes"}
      />
      <Label for="diagnosis_required">Each line needs a diagnosis</Label>
    </p>
    <div class="fields">
      <TextField
        name="filing_limit"
        label="Days allowed to send a claim"
        description="Leave blank if there is no limit."
        inputmode="numeric"
        value={v.filing_limit}
        error={errors.filing_limit}
      />
    </div>
  </Fieldset>

  {#each LINES as n (n)}
    <Fieldset legend={`Line ${n}${n > 1 ? " (optional)" : ""}`}>
      <div class="fields">
        <TextField
          name={`date_${n}`}
          label="Date of service"
          type="date"
          value={v[`date_${n}`]}
          error={errors[`date_${n}`]}
        />
        <SelectField
          name={`system_${n}`}
          label="Code system"
          value={v[`system_${n}`] ?? "opcs4"}
          options={SERVICE_CODES}
        />
        <TextField
          name={`code_${n}`}
          label="Code"
          value={v[`code_${n}`]}
          error={errors[`code_${n}`]}
        />
        <TextField
          name={`quantity_${n}`}
          label="Quantity"
          inputmode="numeric"
          value={v[`quantity_${n}`] ?? "1"}
          error={errors[`quantity_${n}`]}
        />
        <TextField
          name={`amount_${n}`}
          label="Amount for the line"
          inputmode="decimal"
          value={v[`amount_${n}`]}
          error={errors[`amount_${n}`]}
        />
        <TextField
          name={`diagnosis_${n}`}
          label="Diagnosis (ICD-10)"
          value={v[`diagnosis_${n}`]}
        />
      </div>
    </Fieldset>
  {/each}

  <Button type="submit">Check the claim</Button>
</form>

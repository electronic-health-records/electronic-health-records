<script lang="ts">
  import {
    Button,
    ErrorSummary,
    Field,
    Select,
    Table,
    TableBody,
    TableHead,
    TableRow,
    TableTD,
    TableTH,
    TextInput,
    WarningCallout,
  } from "@lilydesignsystem/svelte-headless";
  import { NUMBERS, type NumberField } from "#lib/news2.js";
  import { STRINGS } from "#lib/strings.js";
  import type { PageProps } from "./$types";

  let { form }: PageProps = $props();
  const values = $derived(form?.values ?? {});
  const result = $derived(form?.result ?? null);
  const invalid = $derived<NumberField[]>(form?.invalid ?? []);
  const source = $derived(form?.source ?? null);
</script>

<svelte:head>
  <title>{STRINGS.navNews2} · {STRINGS.brand}</title>
</svelte:head>

<h1>{STRINGS.news2Title}</h1>
<p>{STRINGS.news2Intro}</p>

{#if form?.unavailable}
  <WarningCallout>{STRINGS.unavailable}</WarningCallout>
{/if}
{#if invalid.length > 0}
  <ErrorSummary title={STRINGS.notNumbers}>
    <ul>
      {#each invalid as name (name)}
        <li><a href="#{name}">{STRINGS.fields[name]}</a></li>
      {/each}
    </ul>
  </ErrorSummary>
{/if}

{#if result}
  <section aria-labelledby="result">
    <h2 id="result">{STRINGS.result}</h2>
    {#if result.not_applicable}
      <p><strong>{STRINGS.noScore}.</strong> {result.not_applicable}</p>
    {:else}
      {#if result.total !== null && result.risk}
        <p>
          <strong>{STRINGS.score}: {result.total}.</strong>
          {STRINGS.risk}: {STRINGS.risks[result.risk]}.
        </p>
      {:else}
        <p>
          <strong>{STRINGS.noScore}.</strong>
          {#if result.at_least !== null && result.risk_at_least}
            {STRINGS.atLeast}
            {result.at_least}, {STRINGS.riskAtLeast}
            {STRINGS.risks[result.risk_at_least]}.
          {/if}
        </p>
      {/if}
      {#if result.red.length > 0}
        <p>{STRINGS.red} {result.red.join(", ")}.</p>
      {/if}
      <Table label={STRINGS.result}>
        <TableHead>
          <TableRow>
            <TableTH scope="col">{STRINGS.parameter}</TableTH>
            <TableTH scope="col">{STRINGS.points}</TableTH>
            <TableTH scope="col">{STRINGS.note}</TableTH>
          </TableRow>
        </TableHead>
        <TableBody>
          {#each result.parameters as p (p.parameter)}
            <TableRow>
              <TableTH scope="row">{p.parameter}</TableTH>
              <TableTD>{p.score ?? STRINGS.notScored}</TableTD>
              <TableTD>{p.note ?? ""}</TableTD>
            </TableRow>
          {/each}
        </TableBody>
      </Table>
      {#if result.cautions.length > 0}
        <ul>
          {#each result.cautions as caution (caution)}
            <li>{caution}</li>
          {/each}
        </ul>
      {/if}
    {/if}
    {#if source}
      <p>{STRINGS.limits}: {source.limits}</p>
      <p>{STRINGS.source}: <a href={source.url}>{source.citation}</a></p>
    {:else}
      <WarningCallout>{STRINGS.limitsUnread}</WarningCallout>
    {/if}
  </section>
{/if}

{#snippet choice(
  name: "pregnant" | "supplemental_oxygen" | "spo2_scale" | "consciousness",
  options: [string, string][],
)}
  <Field label={STRINGS.fields[name]} inputId={name}>
    {#snippet children(f)}
      <Select id={f.id} {name} value={values[name] ?? ""}>
        <option value="">{STRINGS.notRecorded}</option>
        {#each options as [value, words] (value)}
          <option {value}>{words}</option>
        {/each}
      </Select>
    {/snippet}
  </Field>
{/snippet}

<form method="POST" autocomplete="off">
  <div class="fields">
    {#each NUMBERS as name (name)}
      <Field
        label={STRINGS.fields[name]}
        inputId={name}
        error={invalid.includes(name) ? STRINGS.notNumber : undefined}
      >
        {#snippet children(f)}
          <TextInput
            id={f.id}
            {name}
            inputmode="decimal"
            value={values[name] ?? ""}
            aria-describedby={f.describedBy}
            aria-invalid={f.invalid || undefined}
          />
        {/snippet}
      </Field>
    {/each}
    {@render choice("spo2_scale", Object.entries(STRINGS.scales))}
    {@render choice("supplemental_oxygen", [
      ["false", STRINGS.air],
      ["true", STRINGS.oxygen],
    ])}
    {@render choice("consciousness", Object.entries(STRINGS.consciousness))}
    {@render choice("pregnant", [
      ["false", STRINGS.no],
      ["true", STRINGS.yes],
    ])}
  </div>
  <Button type="submit">{STRINGS.calculate}</Button>
</form>

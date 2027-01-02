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
  import { ORGANS, RATES, type SofaField } from "#lib/icu.js";
  import { STRINGS } from "#lib/strings.js";
  import type { PageProps } from "./$types";

  let { form }: PageProps = $props();
  const values = $derived(form?.values ?? {});
  const result = $derived(form?.result ?? null);
  const invalid = $derived<SofaField[]>(form?.invalid ?? []);
  const message = (name: SofaField) =>
    !invalid.includes(name)
      ? undefined
      : (RATES as readonly string[]).includes(name)
        ? values.catecholamines !== "given"
          ? STRINGS.rateNotRunning
          : /^0+(\.0*)?$/.test(values[name] ?? "")
            ? STRINGS.everyRateZero
            : STRINGS.needRate
        : name === "glasgow_coma_scale"
          ? STRINGS.notWholeNumber
          : STRINGS.notNumber;
</script>

<svelte:head>
  <title>{STRINGS.navSofa} · {STRINGS.brand}</title>
</svelte:head>

<h1>{STRINGS.sofaTitle}</h1>
<p>{STRINGS.sofaIntro}</p>

{#if form?.unavailable}
  <WarningCallout>{STRINGS.unavailable}</WarningCallout>
{/if}
{#if invalid.length > 0}
  <ErrorSummary title={STRINGS.notNumbers}>
    <ul>
      {#each invalid as name (name)}
        <li><a href="#{name}">{STRINGS.sofaFields[name]}</a></li>
      {/each}
    </ul>
  </ErrorSummary>
{/if}

{#if result}
  <section aria-labelledby="result">
    <h2 id="result">{STRINGS.result}</h2>
    {#if result.total !== null}
      <p><strong>{STRINGS.total}: {result.total}.</strong></p>
    {:else}
      <p>
        <strong>{STRINGS.noTotal}</strong>
        {STRINGS.totalAtLeast}
        {result.at_least}.
      </p>
    {/if}
    <Table label={STRINGS.result}>
      <TableHead>
        <TableRow>
          <TableTH scope="col">{STRINGS.organ}</TableTH>
          <TableTH scope="col">{STRINGS.score}</TableTH>
          <TableTH scope="col">{STRINGS.atLeast}</TableTH>
          <TableTH scope="col">{STRINGS.note}</TableTH>
        </TableRow>
      </TableHead>
      <TableBody>
        {#each ORGANS as organ (organ)}
          <TableRow>
            <TableTH scope="row">{STRINGS.organs[organ]}</TableTH>
            <TableTD>{result[organ].score ?? STRINGS.notScored}</TableTD>
            <TableTD>{result[organ].at_least}</TableTD>
            <TableTD>{result[organ].note}</TableTD>
          </TableRow>
        {/each}
      </TableBody>
    </Table>
  </section>
{/if}

{#snippet choice(name: SofaField, options: [string, string][])}
  <Field label={STRINGS.sofaFields[name]} inputId={name}>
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

{#snippet numeric(name: SofaField, inputmode: "decimal" | "numeric")}
  <Field label={STRINGS.sofaFields[name]} inputId={name} error={message(name)}>
    {#snippet children(f)}
      <TextInput
        id={f.id}
        {name}
        {inputmode}
        value={values[name] ?? ""}
        aria-describedby={f.describedBy}
        aria-invalid={f.invalid || undefined}
      />
    {/snippet}
  </Field>
{/snippet}

<form method="POST" autocomplete="off">
  <div class="fields">
    {@render numeric("pao2_fio2_mmhg", "decimal")}
    {@render choice("respiratory_support", [
      ["false", STRINGS.no],
      ["true", STRINGS.yes],
    ])}
    {@render numeric("platelets_10e9_per_l", "decimal")}
    {@render numeric("bilirubin_umol_per_l", "decimal")}
    {@render numeric("mean_arterial_pressure_mmhg", "decimal")}
    {@render choice(
      "catecholamines",
      Object.entries(STRINGS.catecholamineOptions),
    )}
    <p>{STRINGS.catecholaminesNote}</p>
    {#each RATES as rate (rate)}
      {@render numeric(rate, "decimal")}
    {/each}
    {@render numeric("glasgow_coma_scale", "numeric")}
    {@render numeric("creatinine_umol_per_l", "decimal")}
    {@render numeric("urine_ml_per_day", "decimal")}
  </div>
  <Button type="submit">{STRINGS.calculate}</Button>
</form>

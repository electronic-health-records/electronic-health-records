<script lang="ts">
  import {
    Button,
    ErrorSummary,
    Field,
    Select,
    WarningCallout,
  } from "@lilydesignsystem/svelte-headless";
  import { CAM_BOOLEANS, type CamField } from "#lib/icu.js";
  import { STRINGS } from "#lib/strings.js";
  import type { PageProps } from "./$types";

  let { form }: PageProps = $props();
  const values = $derived(form?.values ?? {});
  const result = $derived(form?.result ?? null);
  const invalid = $derived<CamField[]>(form?.invalid ?? []);
  const key = $derived(
    result === null
      ? null
      : typeof result === "string"
        ? result
        : ("Incomplete" as const),
  );
  const missing = $derived(
    result !== null && typeof result !== "string"
      ? result.Incomplete.missing
      : [],
  );
</script>

<svelte:head>
  <title>{STRINGS.navCamIcu} · {STRINGS.brand}</title>
</svelte:head>

<h1>{STRINGS.camTitle}</h1>
<p>{STRINGS.camIntro}</p>

{#if form?.unavailable}
  <WarningCallout>{STRINGS.unavailable}</WarningCallout>
{/if}
{#if invalid.length > 0}
  <ErrorSummary title={STRINGS.notNumbers}>
    <ul>
      {#each invalid as name (name)}
        <li><a href="#{name}">{STRINGS.camFields[name]}</a></li>
      {/each}
    </ul>
  </ErrorSummary>
{/if}

{#if key}
  <section aria-labelledby="result">
    <h2 id="result">{STRINGS.result}</h2>
    <p><strong>{STRINGS.camResults[key]}</strong></p>
    {#if missing.length > 0}
      <p>{STRINGS.stillNeeded}:</p>
      <ul>
        {#each missing as item (item)}
          <li>{item}</li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<form method="POST" autocomplete="off">
  <div class="fields">
    <Field label={STRINGS.camFields.rass} inputId="rass">
      {#snippet children(f)}
        <Select id={f.id} name="rass" value={values.rass ?? ""}>
          <option value="">{STRINGS.notRecorded}</option>
          {#each Object.entries(STRINGS.rassOptions) as [value, words] (value)}
            <option {value}>{words}</option>
          {/each}
        </Select>
      {/snippet}
    </Field>
    {#each CAM_BOOLEANS as name (name)}
      <Field label={STRINGS.camFields[name]} inputId={name}>
        {#snippet children(f)}
          <Select id={f.id} {name} value={values[name] ?? ""}>
            <option value="">{STRINGS.notRecorded}</option>
            <option value="true">{STRINGS.yes}</option>
            <option value="false">{STRINGS.no}</option>
          </Select>
        {/snippet}
      </Field>
    {/each}
  </div>
  <Button type="submit">{STRINGS.calculate}</Button>
</form>

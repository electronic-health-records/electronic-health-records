<script lang="ts">
  import {
    Button,
    ErrorSummary,
    Field,
    Select,
    TextInput,
    WarningCallout,
  } from "@lilydesignsystem/svelte-headless";
  import { ELEMENTS, type BundleField } from "#lib/icu.js";
  import { STRINGS } from "#lib/strings.js";
  import type { PageProps } from "./$types";

  let { form }: PageProps = $props();
  const values = $derived(form?.values ?? {});
  const result = $derived(form?.result ?? null);
  const invalid = $derived<BundleField[]>(form?.invalid ?? []);
</script>

<svelte:head>
  <title>{STRINGS.navBundle} · {STRINGS.brand}</title>
</svelte:head>

<h1>{STRINGS.bundleTitle}</h1>
<p>{STRINGS.bundleIntro}</p>

{#if form?.unavailable}
  <WarningCallout>{STRINGS.unavailable}</WarningCallout>
{/if}
{#if invalid.length > 0}
  <ErrorSummary title={STRINGS.notNumbers}>
    <ul>
      {#each invalid as name (name)}
        <li>
          <a href="#{name}">
            {STRINGS.elements[
              name.replace("_reason", "") as keyof typeof STRINGS.elements
            ]}
            : {STRINGS.reason}
          </a>
        </li>
      {/each}
    </ul>
  </ErrorSummary>
{/if}

{#if result}
  <section aria-labelledby="result">
    <h2 id="result">{STRINGS.result}</h2>
    <p>
      <strong>
        {result.complete ? STRINGS.dayComplete : STRINGS.dayNotComplete}
      </strong>
    </p>
    <ul>
      <li>{STRINGS.done}: {result.done}</li>
      <li>{STRINGS.notDone}: {result.not_done}</li>
      <li>{STRINGS.notApplicable}: {result.not_applicable}</li>
      <li>{STRINGS.unrecorded}: {result.unrecorded}</li>
    </ul>
  </section>
{/if}

<form method="POST" autocomplete="off">
  <div class="fields">
    {#each ELEMENTS as element (element)}
      {@const reasonName = `${element}_reason` as BundleField}
      <Field label={STRINGS.elements[element]} inputId={element}>
        {#snippet children(f)}
          <Select id={f.id} name={element} value={values[element] ?? ""}>
            <option value="">{STRINGS.notRecorded}</option>
            {#each Object.entries(STRINGS.statuses) as [value, words] (value)}
              <option {value}>{words}</option>
            {/each}
          </Select>
        {/snippet}
      </Field>
      <Field
        label={`${STRINGS.reason} (${STRINGS.elements[element]})`}
        inputId={reasonName}
        error={invalid.includes(reasonName) ? STRINGS.needReason : undefined}
      >
        {#snippet children(f)}
          <TextInput
            id={f.id}
            name={reasonName}
            value={values[reasonName] ?? ""}
            aria-describedby={f.describedBy}
            aria-invalid={f.invalid || undefined}
          />
        {/snippet}
      </Field>
    {/each}
  </div>
  <Button type="submit">{STRINGS.calculate}</Button>
</form>

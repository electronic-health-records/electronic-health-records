<script lang="ts">
  import {
    SummaryList,
    WarningCallout,
  } from "@lilydesignsystem/svelte-headless";
  import { STRINGS } from "#lib/strings.js";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<svelte:head>
  <title>{STRINGS.knowledgeTitle} · {STRINGS.brand}</title>
</svelte:head>

<h1>{STRINGS.knowledgeTitle}</h1>
<p>{STRINGS.knowledgeIntro}</p>

{#if data.knowledge === null || data.site === null}
  <WarningCallout>{STRINGS.unavailable}</WarningCallout>
{:else}
  <p>
    {STRINGS.officer}
    {data.site.clinical_safety_officer ?? STRINGS.noOfficer}
  </p>
  {#each data.knowledge as k (k.id)}
    <section aria-labelledby={k.id}>
      <h2 id={k.id}>{k.title}</h2>
      <SummaryList label={k.title}>
        <dt>{STRINGS.source}</dt>
        <dd>
          <a href={k.source.url} rel="external noreferrer">{k.source.label}</a>
          <br />{k.source.citation}
        </dd>
        <dt>{STRINGS.limits}</dt>
        <dd>{k.source.limits}</dd>
        <dt>{STRINGS.reviewedBy}</dt>
        <dd>{k.source.reviewed_by ?? STRINGS.nobody}</dd>
        <dt>{STRINGS.service}</dt>
        <dd>{k.service ?? STRINGS.noService}</dd>
        <dt>{STRINGS.version}</dt>
        <dd>{k.version}</dd>
      </SummaryList>
    </section>
  {/each}
{/if}

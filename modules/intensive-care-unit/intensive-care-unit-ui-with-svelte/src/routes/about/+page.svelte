<script lang="ts">
  import { WarningCallout } from "@lilydesignsystem/svelte-headless";
  import { officer } from "#lib/officer.js";
  import { STRINGS } from "#lib/strings.js";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<svelte:head>
  <title>{STRINGS.navAbout} · {STRINGS.brand}</title>
</svelte:head>

<h1>{STRINGS.aboutTitle}</h1>
<p>{STRINGS.aboutIntro}</p>

{#if data.tables === null}
  <WarningCallout>{STRINGS.unavailable}</WarningCallout>
{:else}
  <h2>{STRINGS.tables}</h2>
  <ul>
    <li>{data.tables.sofa}</li>
    <li>{data.tables.cam_icu}</li>
  </ul>
  <h2>{STRINGS.notBuilt}</h2>
  <ul>
    {#each data.tables.not_built as item (item)}
      <li>{item}</li>
    {/each}
  </ul>
{/if}
<p>
  {STRINGS.officer}
  {officer(data.site)}
</p>

<script lang="ts">
  import { ErrorSummary } from "@lilydesignsystem/svelte-headless";

  let {
    errors = {},
    refusal,
  }: { errors?: Record<string, string>; refusal?: string } = $props();

  const items = $derived(Object.entries(errors));
</script>

{#if refusal || items.length > 0}
  <!-- Focused when it appears, so a keyboard or screen reader user starts at what to fix. -->
  {#key errors}
    <ErrorSummary
      title="There is a problem"
      {@attach (node: HTMLElement) => node.focus()}
    >
      {#if refusal}<p>{refusal}</p>{/if}
      {#if items.length > 0}
        <ul>
          {#each items as [name, message] (name)}
            <li><a href={`#${name}`}>{message}</a></li>
          {/each}
        </ul>
      {/if}
    </ErrorSummary>
  {/key}
{/if}

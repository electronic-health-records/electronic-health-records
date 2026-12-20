<script lang="ts">
  import { Field, Option, Select } from "@lilydesignsystem/svelte-headless";

  let {
    name,
    label,
    value,
    options,
    error,
  }: {
    name: string;
    label: string;
    value: string;
    options: readonly (readonly [value: string, label: string])[];
    error?: string;
  } = $props();
</script>

<Field {label} {error} errorPrefix="Error:" inputId={name}>
  {#snippet children({ id, describedBy, invalid })}
    <Select
      {id}
      {name}
      {value}
      aria-describedby={describedBy}
      aria-invalid={invalid || undefined}
    >
      {#each options as [option, text] (option)}
        <Option value={option}>{text}</Option>
      {/each}
    </Select>
  {/snippet}
</Field>

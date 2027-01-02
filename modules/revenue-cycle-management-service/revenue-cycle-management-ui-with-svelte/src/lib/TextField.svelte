<script lang="ts">
  import {
    DateInput,
    Field,
    TextInput,
  } from "@lilydesignsystem/svelte-headless";

  let {
    name,
    label,
    value = "",
    error,
    description,
    type = "text",
    inputmode,
  }: {
    name: string;
    label: string;
    value?: string;
    error?: string;
    description?: string;
    type?: "text" | "date";
    inputmode?: "numeric" | "decimal";
  } = $props();
</script>

<!-- The id is the name, so the error summary can link to the field. -->
<Field {label} {description} {error} errorPrefix="Error:" inputId={name}>
  {#snippet children({ id, describedBy, invalid })}
    <!-- Lily's TextInput sets type="text" over any type it is given, so a date needs DateInput. -->
    {#if type === "date"}
      <DateInput
        {id}
        {name}
        {value}
        autocomplete="off"
        aria-describedby={describedBy}
        aria-invalid={invalid || undefined}
      />
    {:else}
      <TextInput
        {id}
        {name}
        {inputmode}
        {value}
        autocomplete="off"
        aria-describedby={describedBy}
        aria-invalid={invalid || undefined}
      />
    {/if}
  {/snippet}
</Field>

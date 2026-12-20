<script lang="ts">
  import { Field, TextInput } from "@lilydesignsystem/svelte-headless";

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
    <TextInput
      {id}
      {name}
      {type}
      {inputmode}
      {value}
      autocomplete="off"
      aria-describedby={describedBy}
      aria-invalid={invalid || undefined}
    />
  {/snippet}
</Field>

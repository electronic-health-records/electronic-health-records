<script lang="ts">
  // The identity form on a patient's record (CQ-70): Lily's record editor over a draft the page makes. In the page, not
  // a dialog, so the patient banner stays in view (H-016). It writes nothing: the page saves what changed.
  import { RecordEditor } from "@lilydesignsystem/svelte-record-editor";
  import { ltr, TEXT } from "#lib/i18n.js";
  import { TICKED, type IdentityDraft } from "#lib/identity-draft.js";
  import {
    BIRTH_KINDS,
    birthOrders,
    nameChoices,
    nationalNumberDisplay,
    type BirthKind,
  } from "#lib/patient.js";

  let {
    draft,
    reason = $bindable(),
    numbers,
    recordedGiven,
    saving,
    onsave,
  }: {
    draft: IdentityDraft;
    reason: string;
    /** The record's different national numbers: with more than one, the person says which to correct. */
    numbers: string[];
    recordedGiven: readonly string[];
    saving: boolean;
    onsave: () => void;
  } = $props();

  function choose(event: Event & { currentTarget: HTMLSelectElement }) {
    const number = event.currentTarget.value;
    draft.change("correcting", number);
    draft.change("nationalNumber", number);
  }

  function chooseBirth(event: Event & { currentTarget: HTMLSelectElement }) {
    draft.change("birthKind", event.currentTarget.value);
    draft.change("birthOrder", "");
  }
  // The draft is not reactive outside Lily's editor, so its changes are counted here, as the editor does.
  let version = $state(0);
  $effect(() =>
    draft.subscribe(() => {
      version += 1;
      const snap = draft.snapshot().draft;
      if (snap.middle?.trim() && snap.noMiddleName === TICKED) {
        draft.change("noMiddleName", "");
      }
    }),
  );
  const names = $derived.by(() => {
    void version;
    return nameChoices(draft.snapshot().draft, recordedGiven);
  });
  const orders = $derived.by(() => {
    void version;
    const { birthKind, birthOrder } = draft.snapshot().draft;
    return birthOrders(birthKind as "" | BirthKind, birthOrder);
  });
</script>

<RecordEditor
  {draft}
  label={TEXT.identityEdit}
  busy={saving}
  onconfirm={() => onsave()}
>
  {#snippet custom(f)}
    {#if f.field.key === "correcting"}
      <select id={f.id} value={f.value || numbers[0]} onchange={choose}>
        {#each numbers as n (n)}
          <option value={n}>{ltr(nationalNumberDisplay(n))}</option>
        {/each}
      </select>
    {:else if f.field.key === "birthKind"}
      <select id={f.id} value={f.value} onchange={chooseBirth}>
        <option value="">{TEXT.births.unset}</option>
        {#each BIRTH_KINDS as k (k)}
          <option value={k}>{TEXT.births.kinds[k]}</option>
        {/each}
      </select>
    {:else if f.field.key === "noMiddleName"}
      <label for={f.id}>
        <input
          id={f.id}
          type="checkbox"
          checked={f.value === TICKED}
          onchange={(e) => {
            const checked = e.currentTarget.checked;
            f.change(checked ? TICKED : "");
            if (checked) draft.change("middle", "");
          }}
        />
        {f.label}
      </label>
    {:else if f.field.key === "goesBy"}
      {#if names.length > 1}
        <label for={f.id}>{f.label}</label>
        <select
          id={f.id}
          value={f.value}
          onchange={(e) => f.change(e.currentTarget.value)}
          aria-describedby={f.hintId}
        >
          <option value="">{TEXT.births.unset}</option>
          {#each names as n (n)}
            <option value={n}>{n}</option>
          {/each}
        </select>
        <small id={f.hintId}>{f.hint}</small>
      {/if}
    {:else if f.field.key === "birthOrder"}
      {#if orders.length > 0}
        <label for={f.id}>{f.label}</label>
        <select
          id={f.id}
          value={f.value}
          onchange={(e) => f.change(e.currentTarget.value)}
        >
          <option value="">{TEXT.births.unset}</option>
          {#each orders as n (n)}
            <option value={n}>{n}</option>
          {/each}
        </select>
      {/if}
    {:else if f.field.key === "temporaryIdentity"}
      <label for={f.id}>
        <input
          id={f.id}
          type="checkbox"
          checked={f.value === TICKED}
          onchange={(e) => f.change(e.currentTarget.checked ? TICKED : "")}
          aria-describedby={f.hintId}
        />
        {f.label}
      </label>
      <small id={f.hintId}>{f.hint}</small>
    {/if}
  {/snippet}
  <label for="identity-reason">{TEXT.reason}</label>
  <input id="identity-reason" bind:value={reason} autocomplete="off" />
  {#snippet actions()}
    <button type="submit" disabled={saving}>{TEXT.save}</button>
  {/snippet}
</RecordEditor>

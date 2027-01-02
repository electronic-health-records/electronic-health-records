<script lang="ts">
  import WrittenUnseen from "./WrittenUnseen.svelte";
  // Implants at a glance (OM-8, H-092), on the summary and the emergency sheet: those in place with their MRI status
  // as recorded, a note when any in place is MR Unsafe or not known, and never "none": an empty list says that it does
  // not mean the patient has none. A list that could not be read says so, apart from one the role may not see.
  import { TEXT } from "#lib/i18n.js";
  import { implantLine, inPlace, type ImplantLoad } from "#lib/implants.js";
  import { localizePath, type Locale } from "#lib/locales.js";

  let {
    implants,
    headingId,
    recordPath,
    locale,
    loud = false,
  }: {
    implants: ImplantLoad | null;
    headingId: string;
    /** The patient's record, where emergency access is opened. */
    recordPath: string;
    locale: Locale;
    /** The emergency sheet's large type for a failure and the MRI note. */
    loud?: boolean;
  } = $props();
</script>

<section aria-labelledby={headingId}>
  <h2 id={headingId}>{TEXT.summaryImplants}</h2>
  {#if implants === null}
    <p role="status">{TEXT.loading}</p>
  {:else if implants.status === 403 && implants.offer}
    <!-- Emergency access would show them: not a matter of role alone, and not "none". -->
    <p class={{ loud }} role="alert">
      {TEXT.implantsLoadFailed}
      <a href={localizePath(recordPath, locale)}>{TEXT.summaryBack}</a>
    </p>
  {:else if implants.status === 403}
    <p>
      {implants.not_viewable ? TEXT.partNotViewable : TEXT.implantsNotShown}
    </p>
  {:else if implants.status !== 200 || !implants.data}
    <p class={{ loud }} role="alert">{TEXT.implantsLoadFailed}</p>
  {:else if implants.data.summary.state === "none-recorded"}
    <p>{TEXT.implantsNoneRecorded}</p>
  {:else}
    {const here = $derived(inPlace(implants.data))}
    {const s = $derived(implants.data.summary)}
    {#if s.mri_unsafe_in_place.length + s.mri_not_known_in_place.length > 0}
      <p class={{ loud }} role="note">
        <strong>{TEXT.implantsMriCheck}</strong>
      </p>
    {/if}
    {#if here.length === 0}
      <p>{TEXT.implantsNoneInPlace}</p>
    {:else}
      <ul>
        {#each here as i (i.id)}
          <li>
            {implantLine(i)}
            <WrittenUnseen of={i} />
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>

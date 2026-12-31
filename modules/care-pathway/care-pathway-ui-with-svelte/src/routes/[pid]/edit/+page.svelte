<script lang="ts">
    // Edit route ("/[pid]/edit") — fetch the existing record, seed the
    // shared form with it, and on submit PUT the update then navigate back
    // to the detail page.
    //
    // State ($state): `pathway` (the fetched seed, null until loaded),
    // `loading`, `error`. The form is rendered only once `pathway` resolves
    // so its one-time seed reads the real values.
    import { onMount } from "svelte";
    import { goto } from "$app/navigation";
    import { page } from "$app/state";
    import CarePathwayForm from "#lib/components/CarePathwayForm.svelte";
    import { CarePathwayRepository } from "#lib/api/care-pathways.js";
    import { ApiError } from "#lib/api/client.js";
    import type { CarePathway } from "#lib/api/types.js";
    import { t } from "#lib/i18n.svelte.js";

    const repo = CarePathwayRepository.withFetch();
    // The pid path param (`?? ""` only to satisfy the optional type).
    const pid = page.params.pid ?? "";

    let pathway = $state<CarePathway | null>(null);
    // The version the form was seeded from, sent back with the save.
    let version: string | null = null;
    let loading = $state(true);
    let error = $state<string | null>(null);

    // Load the record to edit on mount.
    onMount(async () => {
        try {
            const read = await repo.getForEdit(pid);
            version = read.version;
            pathway = read.pathway;
        } catch (err) {
            error = err instanceof Error ? err.message : t("detail.notFound");
        } finally {
            loading = false;
        }
    });

    // Save handler: PUT the updated record, then return to the detail page.
    // A pathway saved by someone else since it was read is not replaced; the
    // form keeps what was typed and shows why.
    async function handleSubmit(updated: CarePathway) {
        try {
            await repo.update(pid, updated, version);
        } catch (err) {
            if (err instanceof ApiError && err.status === 412) {
                throw new Error(t("edit.changedElsewhere"), { cause: err });
            }
            throw err;
        }
        await goto(`/${pid}`);
    }
</script>

<svelte:head><title>{pathway?.name ?? t("edit.fallbackName")} — Main X</title></svelte:head>

<h1>{t("edit.title")}</h1>

{#if loading}
    <p>{t("edit.loading")}</p>
{:else if error}
    <p class="banner" role="alert">{error}</p>
{:else if pathway}
    <CarePathwayForm initial={pathway} submitLabel={t("edit.saveChanges")} onsubmit={handleSubmit} />
{/if}

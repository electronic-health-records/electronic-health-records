<script lang="ts">
    import { page } from "$app/state";
    import type { Snippet } from "svelte";

    let { children }: { children: Snippet } = $props();
</script>

<!-- SvelteKit keeps the page component when only the pid changes, and the page
     reads its pid once: without this, following a duplicate's link would go on
     showing, editing and deleting the pathway left. -->
{#key page.params.pid}
    {@render children()}
{/key}

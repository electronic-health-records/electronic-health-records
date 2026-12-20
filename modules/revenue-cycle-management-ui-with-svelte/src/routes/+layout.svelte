<script lang="ts">
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import dark from "@lilydesignsystem/themes/dark.css?url";
  import light from "@lilydesignsystem/themes/light.css?url";
  import {
    Footer,
    Header,
    NavigationMenu,
    PhaseBanner,
    SkipLink,
  } from "@lilydesignsystem/svelte-headless";
  import type { Snippet } from "svelte";
  import "../app.css";

  let { children }: { children: Snippet } = $props();

  const pages = [
    ["/", "Check a claim"],
    ["/payment-plans", "Payment plan"],
    ["/measures", "Measures"],
  ] as const;

  // For the browser tests: forms are enhanced from here on.
  $effect(() => {
    document.documentElement.dataset.hydrated = "";
  });
</script>

<svelte:head>
  <link
    rel="stylesheet"
    href={light}
    media="not all and (prefers-color-scheme: dark)"
  />
  <link rel="stylesheet" href={dark} media="(prefers-color-scheme: dark)" />
</svelte:head>

<SkipLink label="Skip to the main content" href="#main" />
<Header>
  <p><strong>Revenue cycle management</strong></p>
  <NavigationMenu label="Pages" class="site-nav">
    <ul>
      {#each pages as [path, name] (path)}
        <li>
          <a
            href={resolve(path)}
            aria-current={page.url.pathname === resolve(path)
              ? "page"
              : undefined}
          >
            {name}
          </a>
        </li>
      {/each}
    </ul>
  </NavigationMenu>
  <PhaseBanner label="Status of this service">
    <p>
      <strong>Not for real use.</strong> Do not enter a real person's details. Nothing
      you enter is stored.
    </p>
  </PhaseBanner>
</Header>
<main id="main" tabindex="-1">{@render children()}</main>
<Footer>
  <p>No billing professional has reviewed these checks.</p>
</Footer>

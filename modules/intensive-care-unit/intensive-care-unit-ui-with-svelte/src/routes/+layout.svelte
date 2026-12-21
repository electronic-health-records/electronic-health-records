<script lang="ts">
  import {
    Header,
    NavigationMenu,
    SkipLink,
    WarningCallout,
  } from "@lilydesignsystem/svelte-headless";
  import light from "@lilydesignsystem/themes/light.css?url";
  import dark from "@lilydesignsystem/themes/dark.css?url";
  import "../app.css";
  import type { Snippet } from "svelte";
  import { STRINGS } from "#lib/strings.js";

  let { children }: { children: Snippet } = $props();
</script>

<!-- The theme follows the device, with no script, so it holds without JavaScript. -->
<svelte:head>
  <link
    rel="stylesheet"
    href={light}
    media="not (prefers-color-scheme: dark)"
  />
  <link rel="stylesheet" href={dark} media="(prefers-color-scheme: dark)" />
</svelte:head>

<SkipLink href="#main" label={STRINGS.skip} />
<Header>
  <strong>{STRINGS.brand}</strong>
  <NavigationMenu label={STRINGS.mainNav}>
    <a href="/">{STRINGS.navHome}</a>
    <a href="/sofa">{STRINGS.navSofa}</a>
    <a href="/cam-icu">{STRINGS.navCamIcu}</a>
    <a href="/bundle">{STRINGS.navBundle}</a>
    <a href="/about">{STRINGS.navAbout}</a>
  </NavigationMenu>
</Header>
<main id="main" tabindex="-1">
  <!-- A note, not an alert: it is on every page, and an alert would interrupt each time. -->
  <WarningCallout role="note">{STRINGS.notice}</WarningCallout>
  {@render children()}
</main>

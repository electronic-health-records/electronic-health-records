<script lang="ts">
  import { STRINGS } from "#lib/strings.js";
</script>

<svelte:head><title>{STRINGS.brand}</title></svelte:head>

<h1>{STRINGS.homeTitle}</h1>
<p>{STRINGS.homeIntro}</p>
<ul>
  <li><a href="/sofa">{STRINGS.navSofa}</a></li>
  <li><a href="/cam-icu">{STRINGS.navCamIcu}</a></li>
  <li><a href="/bundle">{STRINGS.navBundle}</a></li>
</ul>

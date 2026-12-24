<script lang="ts">
  import { compose } from '#lib/stores/compose.svelte.ts';
  import ComposerWindow from './ComposerWindow.svelte';
</script>

<!-- The window for a new post, a reply, or several posts in one thread. -->

{#if compose.target}
  <ComposerWindow target={compose.target} />
{/if}

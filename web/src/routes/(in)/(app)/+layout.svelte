<script lang="ts">
  import { page } from '$app/state';
  import type { Snippet } from 'svelte';
  import SignedInFrame from '#lib/features/navigation/frame/SignedInFrame.svelte';

  let { children }: { children: Snippet } = $props();
</script>

<SignedInFrame>
  <!-- Another post, person or event starts fresh: nothing written or opened on the last one stays. -->
  {#key page.params.id ?? page.params.userId}
    {@render children()}
  {/key}
</SignedInFrame>

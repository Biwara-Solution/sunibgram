<script lang="ts">
  import type { Snippet } from 'svelte';
  import AuthGuard from '#lib/components/auth/AuthGuard.svelte';

  let { children }: { children: Snippet } = $props();
</script>

<AuthGuard>{@render children()}</AuthGuard>

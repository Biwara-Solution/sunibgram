<script lang="ts">
  import type { Snippet } from 'svelte';
  import AuthGuard from '#lib/features/auth/guard/AuthGuard.svelte';

  let { children }: { children: Snippet } = $props();
</script>

<AuthGuard>{@render children()}</AuthGuard>

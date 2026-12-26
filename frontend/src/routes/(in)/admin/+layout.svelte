<script lang="ts">
  import type { Snippet } from 'svelte';
  import '../../../styles/admin.css';
  import Frame from '#lib/features/admin/frame/Frame.svelte';

  let { children }: { children: Snippet } = $props();
</script>

<Frame>
  {@render children()}
</Frame>

<script lang="ts">
  import '../../../styles/demo.css';
  import { useQueryClient } from '@tanstack/svelte-query';
  import { onMount } from 'svelte';
  import { startPlayer } from '#lib/features/about/demo/player.ts';

  // Empty: from here the player opens the real pages of the app.
  const client = useQueryClient();
  onMount(() => startPlayer(client));
</script>

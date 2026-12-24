<script lang="ts">
  import { auth } from '#lib/stores/auth.svelte.ts';

  /** Joining, or the way back for someone who already did. */
  const isMember = $derived(auth.user !== null);
</script>

<a href={isMember ? '/' : '/signup'} class="button is-solid">{isMember ? 'Open my feed' : 'Create account'}</a>

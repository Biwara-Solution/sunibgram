<script lang="ts">
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import JoinButton from './JoinButton.svelte';
</script>

{#if auth.user === null}
  <section class="about-end">
    <h2>You already have the email. The rest takes three short forms.</h2>
    <JoinButton />
  </section>
{/if}

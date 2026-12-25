<script lang="ts">
  import Logo from '#lib/ui/icon/Logo.svelte';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import JoinButton from './JoinButton.svelte';

  const isMember = $derived(auth.user !== null);
</script>

<header class="about-header">
  <a href="/about" class="about-logo">
    <Logo size={28} />
    <span aria-hidden="true">Sunibgram</span>
  </a>
  <nav aria-label="About">
    <a href="/about#what">What it does</a>
    <a href="/about/algorithm">How the feed works</a>
    <a href="/about/help">Help</a>
  </nav>
  <div class={isMember ? undefined : 'has-login'}>
    {#if !isMember}
      <a href="/login" class="button">Log in</a>
    {/if}
    <JoinButton />
  </div>
</header>

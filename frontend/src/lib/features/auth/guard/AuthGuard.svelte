<script lang="ts">
  import { goto } from '$app/navigation';
  import { useQueryClient } from '@tanstack/svelte-query';
  import { onMount, type Snippet } from 'svelte';
  import { renewSession } from '#lib/platform/session/session.ts';
  import Logo from '#lib/ui/icon/Logo.svelte';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  let { children }: { children: Snippet } = $props();
  const queryClient = useQueryClient();
  const RETRY_MS = [400, 800, 1600, 3200, 5000];
  let offline = $state(false);

  // Weak internet never signs anyone out: keep trying until the server answers.
  onMount(() => {
    if (auth.token) return;
    let cancelled = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const attempt = async (tries: number) => {
      const result = await renewSession();
      if (cancelled || result.status !== 'transient') return;
      if (tries >= 2) offline = true;
      const wait = result.retryAfterMs ?? RETRY_MS[Math.min(tries, RETRY_MS.length - 1)];
      timer = setTimeout(() => void attempt(tries + 1), wait);
    };
    void attempt(0);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  });

  let wasIn = false;
  $effect(() => {
    if (auth.token) wasIn = true;
    if (!auth.initialized || auth.token) return;
    queryClient.clear();
    // After logging in they come back here, unless they logged out themselves.
    const { pathname, search, hash } = window.location;
    const left = wasIn && !auth.ended;
    const to = left || pathname === '/' ? '/login' : `/login?next=${encodeURIComponent(pathname + search + hash)}`;
    void goto(to, { replace: true });
  });
</script>

{#if auth.initialized && auth.token}
  {@render children()}
{:else}
  <div class="app-start">
    <Logo size={48} />
    <p role="status">
      {#if offline}Couldn't connect. Trying again.{:else}<span class="sr-only">Loading</span>{/if}
    </p>
  </div>
{/if}

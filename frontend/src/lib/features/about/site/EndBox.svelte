<script lang="ts">
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import type { site } from '#lib/features/about/texts/en/site.ts';
  import Clouds from './Clouds.svelte';
  import JoinButton from './JoinButton.svelte';

  let { t }: { t: typeof site } = $props();
</script>

{#if auth.user === null}
  <section class="about-end is-blue">
    <Clouds />
    <div>
      <h2>{t.end.title}</h2>
      <p>{t.end.text}</p>
    </div>
    <div class="about-buttons">
      <JoinButton join={t.join} openFeed={t.openFeed} />
      <a href="mailto:sunibgram@gmail.com" class="button">{t.end.write}</a>
    </div>
  </section>
{/if}

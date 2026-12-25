<script lang="ts">
  import '../../../styles/about.css';
  import '../../../styles/about-menu.css';
  import '../../../styles/about-clouds.css';
  import '../../../styles/about-feature.css';
  import '../../../styles/about-reading.css';
  import '../../../styles/about-story.css';
  import '../../../styles/demo.css';
  import { page } from '$app/state';
  import type { Snippet } from 'svelte';
  import { englishPath, isFront, languageOf } from '#lib/features/about/language/language.ts';
  import Footer from '#lib/features/about/site/Footer.svelte';
  import Header from '#lib/features/about/site/Header.svelte';
  import { site as en } from '#lib/features/about/texts/en/site.ts';
  import { site as id } from '#lib/features/about/texts/id/site.ts';

  let { children }: { children: Snippet } = $props();
  const language = $derived(languageOf(page.url));
  const t = $derived({ en, id }[language]);
  const path = $derived(englishPath(page.url));

  // The app after these pages is in English again.
  $effect(() => {
    document.documentElement.lang = language;
    return () => (document.documentElement.lang = 'en');
  });
</script>

<!-- Safari shows a press only on a page that listens for touches. -->
<svelte:body ontouchstart={() => {}} />

<!-- In the browser / is the feed. Only the server knows that a visitor sees this page there, so Back must ask it. -->
<div class="about" data-sveltekit-reload={isFront(page.url) ? '' : undefined}>
  <Header {t} {language} {path} />
  <main>{@render children()}</main>
  <Footer {t} {language} {path} />
</div>

<script lang="ts">
  import { publicAddress, type Language } from '#lib/features/about/language/language.ts';

  interface PageHeadProps {
    path: string;
    language: Language;
    title: string;
    description: string;
    /** What the page is, for machines, in the words of schema.org. */
    structured?: object[];
    kind?: 'website' | 'article';
  }
  let { path, language, title, description, structured = [], kind = 'website' }: PageHeadProps = $props();
  const address = $derived(publicAddress(path, language));
  const picture = $derived(`https://sunibgram.com/share-${language}.png`);
  const machineText = $derived(
    `<script type="application/ld+json">${JSON.stringify({ '@context': 'https://schema.org', '@graph': structured }).replaceAll('<', '\\u003c')}</${'script'}>`,
  );
</script>

<svelte:head>
  <title>{title}</title>
  <meta name="description" content={description} />
  <link rel="canonical" href={address} />
  <link rel="alternate" hreflang="en" href={publicAddress(path, 'en')} />
  <link rel="alternate" hreflang="id" href={publicAddress(path, 'id')} />
  <link rel="alternate" hreflang="x-default" href={publicAddress(path, 'en')} />
  <meta property="og:type" content={kind} />
  <meta property="og:site_name" content="Sunibgram" />
  <meta property="og:title" content={title} />
  <meta property="og:description" content={description} />
  <meta property="og:url" content={address} />
  <meta property="og:locale" content={language === 'id' ? 'id_ID' : 'en_US'} />
  <meta property="og:image" content={picture} />
  <meta property="og:image:width" content="1200" />
  <meta property="og:image:height" content="630" />
  <meta name="twitter:card" content="summary_large_image" />
  {#if structured.length > 0}
    <!-- eslint-disable-next-line svelte/no-at-html-tags -- our own text -->
    {@html machineText}
  {/if}
</svelte:head>

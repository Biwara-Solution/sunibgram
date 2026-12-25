<script lang="ts">
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Logo from '#lib/ui/icon/Logo.svelte';
  import { THEME_STORAGE_KEY } from '#lib/features/people/settings/useUserSettings.svelte.ts';
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import type { site } from '#lib/features/about/texts/en/site.ts';

  /** `path` is the address of this page in English. */
  let { t, language, path }: { t: typeof site; language: Language; path: string } = $props();
  const columns = $derived.by(() => {
    const [resources, story] = t.groups;
    const [help, feed, ...rules] = resources!.links;
    return [
      { name: t.features.name, links: t.features.pages },
      { name: resources!.name, links: [help!, feed!, { to: '/about/news', name: t.news }] },
      { name: t.about, links: [...story!.links, ...rules] },
    ];
  });
  const LANGUAGES = [
    { code: 'id', name: 'Bahasa Indonesia' },
    { code: 'en', name: 'English' },
  ] as const;

  const switchTheme = () => {
    const root = document.documentElement;
    const theme = root.dataset.theme === 'black' ? 'white' : 'black';
    root.dataset.theme = theme;
    try {
      localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // Private windows can refuse storage. The theme still works for this visit.
    }
  };
</script>

<footer class="about-footer">
  <div class="about-footer-top">
    <div>
      <a href={inLanguage('/about', language)} class="about-logo"><Logo size={30} />Sunibgram</a>
      <p>{t.position}</p>
    </div>
    {#each columns as { name, links }, i (name)}
      <div>
        <h2>{name}</h2>
        <ul>
          {#each links as { to, name } (to)}
            <li><a href={inLanguage(to, language)} aria-current={to === path ? 'page' : undefined}>{name}</a></li>
          {/each}
          {#if i === 1}
            <li><a href="mailto:sunibgram@gmail.com">sunibgram@gmail.com</a></li>
          {/if}
        </ul>
      </div>
    {/each}
  </div>
  <div class="about-footer-end">
    <p>© 2026 Sunibgram. {t.madeBy}</p>
    <div>
      {#each LANGUAGES as { code, name } (code)}
        <a
          href={inLanguage(path, code)}
          hreflang={code}
          aria-label={`${code.toUpperCase()}, ${name}`}
          aria-current={code === language ? 'true' : undefined}>{code.toUpperCase()}</a
        >
      {/each}
      <button type="button" class="icon-button" aria-label={t.theme} title={t.theme} onclick={switchTheme}>
        <Icon name="Sun" size={20} class="is-for-dark" />
        <Icon name="Moon" size={20} class="is-for-light" />
      </button>
    </div>
  </div>
  <div class="about-name" aria-hidden="true"><span>Sunibgram</span></div>
</footer>

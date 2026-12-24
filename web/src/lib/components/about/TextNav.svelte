<script lang="ts" module>
  import { page } from '$app/state';

  const PAGES = [
    ['/about/help', 'Help'],
    ['/about/story', 'Our story'],
    ['/about/news', 'News'],
    ['/about/privacy', 'Privacy'],
    ['/about/terms', 'Terms'],
  ];
</script>

<nav aria-label="Help and legal">
  {#each PAGES as [href, label] (href)}
    <a {href} aria-current={page.url.pathname.startsWith(href) ? 'page' : undefined}>
      {label}</a
    >
  {/each}
</nav>

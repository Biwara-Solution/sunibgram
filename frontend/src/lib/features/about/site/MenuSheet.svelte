<script lang="ts">
  import { afterNavigate } from '$app/navigation';
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import type { site } from '#lib/features/about/texts/en/site.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Logo from '#lib/ui/icon/Logo.svelte';
  import { tick } from 'svelte';
  import JoinButton from './JoinButton.svelte';
  import { MENU_ICONS } from './menuIcons.ts';

  /** The menu on a phone and a tablet. The browser's own dialog, so Back on Android closes it too. */
  let { t, language, path }: { t: typeof site; language: Language; path: string } = $props();
  let sheet: HTMLDialogElement;
  /** The list on the screen, counted from 0. Without one it is the first page of the menu. */
  let chosen = $state<number>();
  let isBack = $state(false);
  const lists = $derived([
    {
      name: t.features.name,
      links: t.features.columns.flat().map(({ to, name, links }) => ({
        to,
        name,
        text: links.map((link) => link.name).join(', '),
      })),
    },
    ...t.groups,
  ]);

  const close = () => sheet.close();
  afterNavigate(close);

  const open = () => {
    chosen = undefined;
    isBack = false;
    sheet.showModal();
  };
  const show = async (list?: number) => {
    const from = chosen;
    isBack = list === undefined;
    chosen = list;
    await tick();
    // What was pressed is gone, so the keyboard goes to what brings it back.
    sheet.querySelector<HTMLElement>(isBack ? `[data-list="${from}"]` : '.about-sheet-back')?.focus();
  };
</script>

<button type="button" class="button about-menu-button" aria-haspopup="dialog" onclick={open}>
  <Icon name="Menu" size={20} />{t.menu}
</button>
<dialog
  bind:this={sheet}
  class="about-sheet"
  aria-label={t.menu}
  oncancel={(e) => {
    if (chosen === undefined) return;
    e.preventDefault();
    void show();
  }}
  onclick={(e) => {
    // A press beside it, or on a link to a part of this page, which opens no other page.
    if (e.target === sheet || (e.target as Element).closest('a')) close();
  }}
>
  <div class="about-sheet-bar">
    {#if chosen === undefined}
      <a href={inLanguage('/about', language)} class="about-logo">
        <Logo size={30} />
        <span aria-hidden="true">Sunibgram</span>
      </a>
    {:else}
      <button type="button" class="button about-sheet-back" onclick={() => show()}>
        <Icon name="ChevronLeft" size={20} />{t.back}
      </button>
    {/if}
    <button type="button" class="button" onclick={close}><Icon name="X" size={20} />{t.close}</button>
  </div>
  {#key chosen}
    <nav class={['about-sheet-list', isBack && 'is-back']} aria-label={t.menuLabel}>
      {#if chosen === undefined}
        <ul class="is-first">
          {#each lists as { name }, i (i)}
            <li>
              <button type="button" data-list={i} onclick={() => show(i)}>{name}<Icon name="ChevronRight" size={20} /></button>
            </li>
          {/each}
          <li>
            <a href={inLanguage('/about/news', language)} aria-current={path === '/about/news' ? 'page' : undefined}>
              {t.news}
            </a>
          </li>
        </ul>
      {:else}
        <h2>{lists[chosen]!.name}</h2>
        <ul>
          {#each lists[chosen]!.links as { to, name, text } (to)}
            <li>
              <a href={inLanguage(to, language)} aria-current={to === path ? 'page' : undefined}>
                <span class="about-panel-icon"><Icon name={MENU_ICONS[to]!} size={20} /></span>
                <span><b>{name}</b><small>{text}</small></span>
              </a>
            </li>
          {/each}
        </ul>
      {/if}
    </nav>
  {/key}
  <div class="about-sheet-end">
    <JoinButton join={t.join} openFeed={t.openFeed} />
    {#if auth.user === null}
      <a href="/login" class="button">{t.login}</a>
    {/if}
  </div>
</dialog>

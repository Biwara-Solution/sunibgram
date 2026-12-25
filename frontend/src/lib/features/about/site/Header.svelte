<script lang="ts">
  import { afterNavigate } from '$app/navigation';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Logo from '#lib/ui/icon/Logo.svelte';
  import { inLanguage, type Language } from '#lib/features/about/language/language.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import type { site } from '#lib/features/about/texts/en/site.ts';
  import Piece from '#lib/features/about/pieces/Piece.svelte';
  import type { PieceName } from '#lib/features/about/pieces/pieces.ts';
  import JoinButton from './JoinButton.svelte';
  import MenuSheet from './MenuSheet.svelte';
  import { MENU_ICONS } from './menuIcons.ts';

  /** `path` is the address of this page in English. */
  let { t, language, path }: { t: typeof site; language: Language; path: string } = $props();
  let header: HTMLElement;
  /** In the order of `t.groups`. */
  const GROUP_PIECES: PieceName[] = ['whySmall', 'insightsSmall'];

  const close = () => header.querySelectorAll('details[open]').forEach((group) => group.removeAttribute('open'));
  afterNavigate(close);

  const onkeydown = (e: KeyboardEvent) => {
    const group = e.key === 'Escape' && header.querySelector('details[open]');
    if (!group) return;
    close();
    // The keyboard goes back to what opened it.
    group.querySelector('summary')!.focus();
  };
  const onclick = (e: MouseEvent) => {
    const target = e.target as Element;
    // A link to a part of this page does not go to another page, so nothing else closes the menu.
    if (target.closest('.about-panel a') || !header.contains(target)) close();
  };
</script>

<svelte:window {onkeydown} {onclick} />

{#snippet list(links: { to: string; name: string; text: string }[])}
  <ul>
    {#each links as { to, name, text } (to)}
      <li>
        <a href={inLanguage(to, language)} aria-current={to === path ? 'page' : undefined}>
          <span class="about-panel-icon"><Icon name={MENU_ICONS[to]!} size={18} /></span>
          <span><b>{name}</b><small>{text}</small></span>
        </a>
      </li>
    {/each}
  </ul>
{/snippet}
{#snippet card(piece: PieceName, { to, title, link }: { to: string; title: string; link: string })}
  <div class="about-panel-card is-blue">
    <Piece name={piece} {language} />
    <div>
      <p>{title}</p>
      <a href={inLanguage(to, language)}>{link}</a>
    </div>
  </div>
{/snippet}

<header bind:this={header} class="about-header">
  <a href={inLanguage('/about', language)} class="about-logo">
    <Logo size={30} />
    <span aria-hidden="true">Sunibgram</span>
  </a>
  <nav aria-label={t.menuLabel}>
    <details name="about-menu">
      <summary>{t.features.name}<Icon name="ChevronDown" size={16} /></summary>
      <div class="about-panel">
        <div class="about-panel-main">
          {#each t.features.columns as groups (groups[0].to)}
            <div>
              {#each groups as { to, name, links } (to)}
                <p class="about-panel-title">
                  <a href={inLanguage(to, language)} aria-current={to === path ? 'page' : undefined}>{name}</a>
                </p>
                {@render list(links)}
              {/each}
            </div>
          {/each}
          {@render card('day', t.features.card)}
        </div>
      </div>
    </details>
    {#each t.groups as { name, links, card: about }, i (name)}
      <details name="about-menu">
        <summary>{name}<Icon name="ChevronDown" size={16} /></summary>
        <div class="about-panel">
          <div class="about-panel-main is-group">
            {@render list(links)}
            {@render card(GROUP_PIECES[i]!, about)}
          </div>
        </div>
      </details>
    {/each}
    <a href={inLanguage('/about/news', language)} class="about-menu-link">{t.news}</a>
    {#if auth.user === null}
      <a href="/login" class="about-menu-link about-menu-end">{t.login}</a>
    {/if}
  </nav>
  <div class="about-header-end">
    <JoinButton join={t.join} openFeed={t.openFeed} />
    <MenuSheet {t} {language} {path} />
  </div>
</header>

<script lang="ts" module>
  const FILES = import.meta.glob<string>('./*.webp', { eager: true, query: '?url', import: 'default' });
</script>

<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import { sizeOf, type PieceName } from './pieces.ts';

  interface PieceProps {
    name: PieceName;
    language: Language;
    /** What it shows. Without it the text beside it says the same. */
    alt?: string;
    /** The picture at the top of a page is there from the start. */
    isFirst?: boolean;
    hasNumbers?: boolean;
  }
  let { name, language, alt = '', isFirst = false, hasNumbers = false }: PieceProps = $props();
  const size = $derived(sizeOf(name, language));
</script>

<div class="about-piece" style:max-width={`${size.width}px`}>
  {#each ['light', 'dark'] as theme (theme)}
    <img
      src={FILES[`./${name}-${language}-${theme}.webp`]}
      {alt}
      width={size.width}
      height={size.height}
      loading={isFirst ? 'eager' : 'lazy'}
      fetchpriority={isFirst ? 'high' : undefined}
      class={`is-for-${theme}`}
    />
  {/each}
  {#if hasNumbers}
    {#each size.marks as [x, y], i (i)}
      <span class="about-number" style:left={`${x}%`} style:top={`${y}%`} aria-hidden="true">{i + 1}</span>
    {/each}
  {/if}
</div>

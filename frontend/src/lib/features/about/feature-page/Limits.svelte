<script lang="ts">
  import type { Language } from '#lib/features/about/language/language.ts';
  import Piece from '#lib/features/about/pieces/Piece.svelte';
  import { sizeOf, type PieceName } from '#lib/features/about/pieces/pieces.ts';
  import type { RowList } from '#lib/features/about/texts/page.ts';

  /** A real window of the app with numbers on it, and beside it what each number means. */
  let { t, piece, language }: { t: RowList; piece: PieceName; language: Language } = $props();
  const numbers = $derived(sizeOf(piece, language).marks!.length);
</script>

<section class="about-section about-limits">
  <div>
    <h2>{t.title}</h2>
    <dl>
      {#each t.rows as { name, text }, i (name)}
        <div>
          <dt>{#if i < numbers}<span class="about-number">{i + 1}</span>{/if}{name}</dt>
          <dd>{text}</dd>
        </div>
      {/each}
    </dl>
  </div>
  <Piece name={piece} {language} hasNumbers />
</section>

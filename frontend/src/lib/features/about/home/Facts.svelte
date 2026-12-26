<script lang="ts">
  import type { RowList } from '#lib/features/about/texts/page.ts';

  /** What Sunibgram is, in five answers. The first one is the large one. */
  let { t }: { t: RowList } = $props();
</script>

<section class="about-section about-facts">
  <h2>{t.title}</h2>
  <dl>
    {#each t.rows as { name, text } (name)}
      <div>
        <dt>{name}</dt>
        <dd>{text}</dd>
      </div>
    {/each}
  </dl>
</section>

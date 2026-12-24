<script lang="ts">
  import type { Snippet } from 'svelte';
  import Page from './Page.svelte';

  interface TwoPaneProps {
    /** On a phone and a small window only one of the two shows. */
    show: 'list' | 'page';
    title: string;
    extra?: Snippet;
    list: Snippet;
    children: Snippet;
  }
  /** A list of places on the left, the chosen one on the right. The children bring their own Page. */
  let { show, title, extra, list, children }: TwoPaneProps = $props();
</script>

<div class="two-pane" data-show={show}>
  <section aria-label={title}>
    <Page {title} {extra} phoneExtra={extra} isList>
      {@render list()}
    </Page>
  </section>
  <div>{@render children()}</div>
</div>

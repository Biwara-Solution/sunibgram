<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';

  interface Props {
    /** Repeats what failed. */
    retry?: () => void;
    style?: string;
    children: Snippet;
  }
  /** Something in a form, window or list failed. A wrong field says so under itself: FieldProblem. */
  let { retry, style, children }: Props = $props();
</script>

<div role="alert" class="problem" {style}>
  <Icon name="AlertTriangle" size={18} />
  <p>
    {@render children()}
    {#if retry}<button type="button" onclick={retry}>Try again</button>{/if}
  </p>
</div>

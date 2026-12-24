<script lang="ts">
  import type { SVGAttributes } from 'svelte/elements';
  import { SHAPES, type IconName } from './icons.ts';

  type Props = SVGAttributes<SVGSVGElement> & { name: IconName; size?: number | string; style?: string };
  /** `fill="currentColor"` gives the pressed version. */
  let { name, size = 20, style, ...rest }: Props = $props();
</script>

<svg
  aria-hidden={rest['aria-label'] ? undefined : true}
  role={rest['aria-label'] ? 'img' : undefined}
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={1.9}
  {...rest}
  style="flex: none; {style ?? ''}"
>
  <!-- eslint-disable-next-line svelte/no-at-html-tags -- our own drawings -->
  {@html SHAPES[name]}
</svg>

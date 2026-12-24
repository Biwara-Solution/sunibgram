<script lang="ts" module>
  import { smallPhoto } from '#lib/platform/photos/photo.ts';

  const SIZE_MAP = { sm: 32, md: 40, lg: 84 } as const;

  // Dark enough for white letters in both themes. The first letter picks the shade, so a person keeps theirs.
  const SHADES = ['#3f4a5a', '#5a4a3f', '#46553f', '#57435a', '#3f5557', '#4d4d56', '#5b4248', '#41506a', '#54513c'];
</script>

<script lang="ts">
  interface AvatarProps {
    username: string;
    avatarUrl?: string | null;
    size?: keyof typeof SIZE_MAP | number;
    class?: string;
    style?: string;
  }
  /** Decorative: the name always stands next to it. */
  let { username, avatarUrl, size = 'md', class: className, style }: AvatarProps = $props();
  const px = $derived(typeof size === 'number' ? size : SIZE_MAP[size]);
  const src = $derived(avatarUrl?.trim() ? smallPhoto(avatarUrl, px) : undefined);
  /** The address that did not load. */
  let broken = $state<string>();
  const parts = $derived(username.split(/[\s._-]+/).filter(Boolean));
  const initials = $derived((parts.length > 1 ? parts[0][0] + parts[1][0] : username.slice(0, 1)).toUpperCase());
</script>

<span
  aria-hidden="true"
  class={['relative flex shrink-0 overflow-hidden rounded-full', className]}
  style:width={`${px}px`}
  style:height={`${px}px`}
  {style}
>
  {#if src && src !== broken}
    <img
      {src}
      alt=""
      width={px}
      height={px}
      class="aspect-square h-full w-full object-cover"
      onerror={() => (broken = src)}
    />
  {:else}
    <span
      class="flex h-full w-full items-center justify-center rounded-full"
      style:background={SHADES[(username.charCodeAt(0) || 0) % SHADES.length]}
      style:color="#fff"
      style:font-size={`${Math.max(11, Math.round(px * 0.36))}px`}
      style:font-weight="600">{initials}</span
    >
  {/if}
</span>

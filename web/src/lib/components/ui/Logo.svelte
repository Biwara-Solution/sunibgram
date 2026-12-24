<script lang="ts">
  let { size = 28, class: className }: { size?: number; class?: string } = $props();
</script>

<!-- A post and its reply: two speech shapes that lock into an S. One flat colour, never tilted or animated. -->
<svg
  role="img"
  aria-label="Sunibgram"
  width={size}
  height={size}
  viewBox="0 0 64 64"
  fill="currentColor"
  class={className}
  style="flex: none"
>
  <path d="M21 8H46a9 9 0 0 1 0 18H24L12 32V17a9 9 0 0 1 9-9Z" />
  <path d="M43 56H18a9 9 0 0 1 0-18H40L52 32V47a9 9 0 0 1-9 9Z" />
</svg>

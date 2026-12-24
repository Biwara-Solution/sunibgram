<script lang="ts">
  import { facultyCode } from './facultyTag.ts';

  /** The small bookmark-like tag beside a name. The full name shows on hover and is read aloud. */
  let { name }: { name?: string | null } = $props();
</script>

{#if name}
  <span title={name} class="faculty-tag">
    <span aria-hidden="true">{facultyCode(name)}</span>
    <span class="sr-only">{name}</span>
  </span>
{/if}

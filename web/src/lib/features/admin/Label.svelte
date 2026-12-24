<script lang="ts">
  import type { Status } from './parts.ts';

  let { text, tone }: Status = $props();
</script>

<span class={`adm-label is-${tone}`}>{text}</span>

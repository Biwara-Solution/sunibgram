<script lang="ts">
  import { errorText } from '#lib/platform/errors/errorText.ts';

  /** Something did not load. What the reader typed or chose stays. */
  let { title, error, retry }: { title: string; error: unknown; retry: () => void } = $props();
</script>

<div role="alert" class="adm-failed">
  <div>
    <b>{title}</b>
    <p>{errorText(error, 'The server did not answer.')}</p>
  </div>
  <button type="button" class="button is-small" onclick={retry}> Retry</button>
</div>

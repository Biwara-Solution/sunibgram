<script lang="ts">
  /** The content of a sheet or a page while it loads. */
  let { name }: { name: string } = $props();
</script>

<div role="status">
  <span class="sr-only">Loading {name}</span>
  <span class="bone" style:height="120px"></span>
  <span class="bone" style:height="200px" style:margin-top="12px"></span>
</div>

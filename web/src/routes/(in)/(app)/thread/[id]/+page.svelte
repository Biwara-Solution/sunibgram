<script lang="ts">
  import { page } from '$app/state';
  import Page from '#lib/components/layout/Page.svelte';
  import OpenPost from './OpenPost.svelte';
</script>

<Page title="Post" back="/">
  <OpenPost id={Number(page.params.id)} />
</Page>

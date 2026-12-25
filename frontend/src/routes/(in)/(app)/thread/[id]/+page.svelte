<script lang="ts">
  import { page } from '$app/state';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import OpenPost from '#lib/features/posts/show-post/OpenPost.svelte';
</script>

<Page title="Post" back="/">
  <OpenPost id={Number(page.params.id)} />
</Page>

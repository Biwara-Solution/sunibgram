<script lang="ts">
  import PostSkeleton from './PostSkeleton.svelte';
</script>

<div role="status" aria-label="Loading posts">
  <PostSkeleton />
  <PostSkeleton photo />
  <PostSkeleton />
</div>

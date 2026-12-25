<script lang="ts">
  import PostSkeletons from '#lib/features/posts/view/PostSkeletons.svelte';
</script>

<div role="status" aria-label="Loading profile" class="profile-head">
  <div class="profile-top">
    <div style:flex="1">
      <span class="bone" style:width="160px" style:height="24px"></span>
      <span class="bone" style:width="110px" style:height="14px" style:margin-top="12px"></span>
    </div>
    <span class="bone" style:width="76px" style:height="76px" style:border-radius="50%"></span>
  </div>
  <span class="bone" style:width="70%" style:height="14px" style:margin-top="18px"></span>
  <span class="bone" style:height="44px" style:margin-top="18px" style:border-radius="8px"></span>
</div>
<PostSkeletons />

<script lang="ts">
  import ActivityList from '#lib/components/activity/ActivityList.svelte';
  import { useActivityVisit } from '#lib/hooks/useActivity.svelte.ts';

  useActivityVisit();
</script>

<ActivityList filter={null} />

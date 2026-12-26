<script lang="ts">
  import ActivityList from '#lib/features/activity/list-activity/ActivityList.svelte';
  import { useActivityVisit } from '#lib/features/activity/list-activity/useActivity.svelte.ts';

  useActivityVisit();
</script>

<ActivityList filter={null} />

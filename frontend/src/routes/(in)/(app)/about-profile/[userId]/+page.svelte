<script lang="ts" module>
  import { page } from '$app/state';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useProfile } from '#lib/features/people/show-profile/useProfile.svelte.ts';
  import { useUsernameHistory } from '#lib/features/people/show-profile/useUsernameHistory.svelte.ts';
  import { parseTime } from '#lib/platform/time/time.ts';

  const day = (time: string) =>
    parseTime(time).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
</script>

<script lang="ts">
  /** Helps to see whether an account is who it says it is. */
  const userId = $derived(Number(page.params.userId));
  const profileResult = useProfile(() => userId);
  const { data: user, isError, refetch } = $derived(profileResult);
  const usernameHistoryResult = useUsernameHistory(() => userId);
  const { data: history } = $derived(usernameHistoryResult);
</script>

<Page title="About this account" back={`/profile/${userId}`}>
  {#if isError}
    <Empty icon="AlertTriangle" title="Couldn't load this account">
      <button type="button" class="button is-solid" onclick={() => void refetch()}> Try again</button>
    </Empty>
  {:else if !user}
    <div role="status" aria-label="Loading account" class="account-facts">
      <span class="bone" style:height="120px"></span>
    </div>
  {:else}
    <dl class="account-facts">
      <dt>Account</dt>
      <dd>{user.username}</dd>
      {#if user.faculty}
        <dt>Faculty</dt>
        <dd>{user.faculty.faculty_name}</dd>
      {/if}
      {#if user.faculty_location}
        <dt>Campus</dt>
        <dd>{user.faculty_location.name}</dd>
      {/if}
      {#if user.created_at}
        <dt>Joined</dt>
        <dd>{day(user.created_at)}</dd>
      {/if}
      {#if history}
        <dt>Earlier usernames</dt>
        <dd>
          {#if history.count === 0}
            None
          {:else}
            {#each history.changes as change (change.changed_at)}
              <p>
                {change.old_username || 'Not recorded'}, until {day(change.changed_at)}
              </p>
            {/each}
          {/if}
        </dd>
      {/if}
    </dl>
  {/if}
</Page>

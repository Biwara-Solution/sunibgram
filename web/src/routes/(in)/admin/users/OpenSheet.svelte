<script lang="ts">
  import Card from '#lib/components/admin/Card.svelte';
  import Failed from '#lib/components/admin/Failed.svelte';
  import Sheet from '#lib/components/admin/Sheet.svelte';
  import { useAdminQuery } from '#lib/hooks/useAdmin.svelte.ts';
  import { getUser, type AdminUser, type AdminUserDetail } from '#lib/services/admin.ts';
  import CloseAccount from './CloseAccount.svelte';
  import Person from './Person.svelte';

  let { user, onClose }: { user: AdminUser; onClose: () => void } = $props();
  let asking = $state(false);
  const adminQueryResult = useAdminQuery(
    () => ['user', user.user_id],
    (token) => getUser(user.user_id, token),
  );
  const { data, error, isError, refetch } = $derived(adminQueryResult);
  const number = (key: 'post_count' | 'follower_count' | 'report_count') =>
    (data satisfies AdminUserDetail | undefined)?.[key].toLocaleString('en');
</script>

<Sheet title="User" text="Opened from the list" {onClose}>
  {#snippet footer()}
    {#if user.role_name !== 'admin'}
      <button type="button" class="button is-danger" onclick={() => (asking = true)}>Close account</button>
    {/if}
    <a href={`/profile/${user.user_id}`} class="button">Open profile</a>
  {/snippet}
  <Person {user} />
  {#if isError}
    <Failed title="Couldn't load the numbers" {error} retry={() => void refetch()} />
  {:else}
    <Card
      title="In the app"
      facts={[
        ['Posts', number('post_count')],
        ['Followers', number('follower_count')],
        ['Reports about this account', number('report_count')],
      ]}
    />
  {/if}
  {#if asking}
    <CloseAccount {user} onDone={onClose} onClose={() => (asking = false)} />
  {/if}
</Sheet>

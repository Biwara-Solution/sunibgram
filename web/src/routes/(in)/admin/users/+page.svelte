<script lang="ts">
  import Head from '#lib/components/admin/Head.svelte';
  import Label from '#lib/components/admin/Label.svelte';
  import List from '#lib/components/admin/List.svelte';
  import { monthOf, roleLabel } from '#lib/components/admin/parts.ts';
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import { useAdminList, useAdminQuery } from '#lib/hooks/useAdmin.svelte.ts';
  import { getUsers, ROLES, type AdminUser } from '#lib/services/admin.ts';
  import ClosedSheet from './ClosedSheet.svelte';
  import OpenSheet from './OpenSheet.svelte';

  const list = useAdminList('users', getUsers);
  const adminQueryResult = useAdminQuery(() => ['roles'], ROLES.get);
  const { data: roles = [] } = $derived(adminQueryResult);
  let open = $state<AdminUser>();
</script>

{#snippet userCell(u: AdminUser)}
  <div class="adm-person">
    <Avatar username={u.username} avatarUrl={u.avatar_url} size={28} />
    <div>
      <button type="button" class="adm-open" onclick={() => (open = u)}>
        {u.username}
      </button>
      <small>{u.name}</small>
    </div>
  </div>
{/snippet}

{#snippet roleCell(u: AdminUser)}
  {#if u.closed_at}
    <Label text="Closed" tone="red" />
  {:else}
    {roleLabel(u.role_name)}
  {/if}
{/snippet}

<Head title="Users" />
<List
  {list}
  name={['account', 'accounts']}
  search="Name, username or email"
  filter={{ label: 'Role', options: Object.fromEntries(roles.map((r) => [r.name, roleLabel(r.name)])) }}
  rowKey={(u) => u.user_id}
  empty="New accounts show here."
  columns={[
    {
      title: 'User',
      width: 28,
      cell: userCell,
    },
    { title: 'Email', width: 20, wide: true, text: (u) => u.email },
    { title: 'Role', width: 14, cell: roleCell },
    { title: 'Faculty', width: 24, wide: true, text: (u) => u.faculty?.faculty_name ?? 'Not chosen' },
    { title: 'Joined', width: 14, wide: true, text: (u) => monthOf(u.created_at) },
  ]}
/>
{#if open?.closed_at}
  <ClosedSheet user={open} closedAt={open.closed_at} onClose={() => (open = undefined)} />
{:else if open}
  <OpenSheet user={open} onClose={() => (open = undefined)} />
{/if}

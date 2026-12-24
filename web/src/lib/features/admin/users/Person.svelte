<script lang="ts">
  import Card from '#lib/features/admin/Card.svelte';
  import { monthOf, roleLabel } from '#lib/features/admin/parts.ts';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import type { AdminUser } from './api.ts';

  let { user }: { user: AdminUser } = $props();
</script>

<div class="adm-person is-large">
  <Avatar username={user.username} avatarUrl={user.avatar_url} size={56} />
  <div>
    <h3>{user.username}</h3>
    <p>{user.name}</p>
  </div>
</div>
<Card
  title="Account"
  facts={[
    ['Email', user.email],
    ['Role', roleLabel(user.role_name)],
    ['Faculty', user.faculty?.faculty_name ?? 'Not chosen'],
    ['Joined', monthOf(user.created_at)],
  ]}
/>

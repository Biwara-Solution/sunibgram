'use client';

import Link from 'next/link';
import { useState } from 'react';
import { List } from '@/components/admin/List';
import { Card, Failed, Head, monthOf, roleLabel, Sheet } from '@/components/admin/parts';
import { Avatar } from '@/components/shared/Avatar';
import { useAdminList, useAdminQuery } from '@/hooks/useAdmin';
import { getUser, getUsers, ROLES, type AdminUser, type AdminUserDetail } from '@/lib/services/admin';

function UserSheet({ user, onClose }: { user: AdminUser; onClose: () => void }) {
  const { data, error, isError, refetch } = useAdminQuery(['user', user.user_id], (token) => getUser(user.user_id, token));
  const number = (key: 'post_count' | 'follower_count' | 'report_count') =>
    data ? (data satisfies AdminUserDetail)[key].toLocaleString('en') : <span className="bone" style={{ width: 32, height: 16 }} />;
  return (
    <Sheet
      title="User"
      text="Opened from the list"
      onClose={onClose}
      footer={
        <Link href={`/profile/${user.user_id}`} className="button">
          Open profile
        </Link>
      }
    >
      <div className="adm-person is-large">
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
      {isError ? (
        <Failed title="Couldn't load the numbers" error={error} retry={() => void refetch()} />
      ) : (
        <Card
          title="In the app"
          facts={[
            ['Posts', number('post_count')],
            ['Followers', number('follower_count')],
            ['Reports about this account', number('report_count')],
          ]}
        />
      )}
    </Sheet>
  );
}

export default function AdminUsersPage() {
  const list = useAdminList('users', getUsers);
  const { data: roles = [] } = useAdminQuery(['roles'], ROLES.get);
  const [open, setOpen] = useState<AdminUser>();

  return (
    <>
      <Head title="Users" />
      <List
        list={list}
        name={['account', 'accounts']}
        search="Name, username or email"
        filter={{ label: 'Role', options: Object.fromEntries(roles.map((r) => [r.name, roleLabel(r.name)])) }}
        rowKey={(u) => u.user_id}
        empty="New accounts show here."
        columns={[
          {
            title: 'User',
            width: 28,
            cell: (u) => (
              <div className="adm-person">
                <Avatar username={u.username} avatarUrl={u.avatar_url} size={28} />
                <div>
                  <button type="button" className="adm-open" onClick={() => setOpen(u)}>
                    {u.username}
                  </button>
                  <small>{u.name}</small>
                </div>
              </div>
            ),
          },
          { title: 'Email', width: 20, wide: true, cell: (u) => u.email },
          { title: 'Role', width: 14, cell: (u) => roleLabel(u.role_name) },
          { title: 'Faculty', width: 24, wide: true, cell: (u) => u.faculty?.faculty_name ?? 'Not chosen' },
          { title: 'Joined', width: 14, wide: true, cell: (u) => monthOf(u.created_at) },
        ]}
      />
      {open && <UserSheet user={open} onClose={() => setOpen(undefined)} />}
    </>
  );
}

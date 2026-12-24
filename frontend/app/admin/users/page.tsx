'use client';

import Link from 'next/link';
import { useState } from 'react';
import { toast } from 'sonner';
import { List } from '@/components/admin/List';
import { Card, exactTime, Failed, Head, Label, monthOf, roleLabel, Sheet } from '@/components/admin/parts';
import { Avatar } from '@/components/shared/Avatar';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { Ask } from '@/components/ui/Modal';
import { useAdminAction, useAdminList, useAdminQuery } from '@/hooks/useAdmin';
import { errorText } from '@/lib/errorText';
import { offWhile } from '@/lib/offWhile';
import { closeAccount, getUser, getUsers, reopenAccount, ROLES, type AdminUser, type AdminUserDetail } from '@/lib/services/admin';

const REASON_MAX = 500;

function CloseAccount({ user, onDone, onClose }: { user: AdminUser; onDone: () => void; onClose: () => void }) {
  const [reason, setReason] = useState('');
  const [problem, setProblem] = useState<string>();
  const close = useAdminAction((_: void, token) => closeAccount(user.user_id, reason.trim(), token), { quiet: true });
  return (
    <Ask
      title={`Close the account of ${user.username}?`}
      text="They are logged out, cannot log in, and nobody sees their profile or posts. You can open it again."
      ok={close.isPending ? 'Closing' : 'Close account'}
      danger
      busy={close.isPending}
      error={close.error ? errorText(close.error, "Couldn't close the account. Try again.") : undefined}
      onOk={() => {
        if (!reason.trim()) setProblem('Write a reason first.');
        else
          close.mutate(undefined, {
            onSuccess: () => {
              toast('Account closed');
              onDone();
            },
          });
      }}
      onClose={onClose}
    >
      <label className="field">
        Reason, they get it by email
        <textarea
          value={reason}
          rows={3}
          maxLength={REASON_MAX}
          onChange={(e) => {
            setReason(e.target.value);
            setProblem(undefined);
          }}
          {...problemProps('reason-problem', problem)}
        />
        <FieldProblem id="reason-problem" text={problem} />
      </label>
    </Ask>
  );
}

function UserSheet({ user, onClose }: { user: AdminUser; onClose: () => void }) {
  return user.closed_at ? <ClosedSheet user={user} closedAt={user.closed_at} onClose={onClose} /> : <OpenSheet user={user} onClose={onClose} />;
}

function Person({ user }: { user: AdminUser }) {
  return (
    <>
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
    </>
  );
}

function ClosedSheet({ user, closedAt, onClose }: { user: AdminUser; closedAt: string; onClose: () => void }) {
  const open = useAdminAction((_: void, token) => reopenAccount(user.user_id, token), { quiet: true });
  return (
    <Sheet
      title="User"
      text="This account is closed"
      onClose={onClose}
      footer={
        <>
          {open.error && (
            <p role="alert" className="error-text">
              {errorText(open.error, "Couldn't open the account. Try again.")}
            </p>
          )}
          <button
            type="button"
            className="button"
            {...offWhile(open.isPending)}
            onClick={() =>
              open.mutate(undefined, {
                onSuccess: () => {
                  toast('Account is open again');
                  onClose();
                },
              })
            }
          >
            Open account again
          </button>
        </>
      }
    >
      <Person user={user} />
      <Card title="Closed" facts={[['When', exactTime(closedAt)]]}>
        <p className="adm-quote">{user.closed_reason}</p>
      </Card>
    </Sheet>
  );
}

function OpenSheet({ user, onClose }: { user: AdminUser; onClose: () => void }) {
  const [asking, setAsking] = useState(false);
  const { data, error, isError, refetch } = useAdminQuery(['user', user.user_id], (token) => getUser(user.user_id, token));
  const number = (key: 'post_count' | 'follower_count' | 'report_count') =>
    data ? (data satisfies AdminUserDetail)[key].toLocaleString('en') : <span className="bone" style={{ width: 32, height: 16 }} />;
  return (
    <Sheet
      title="User"
      text="Opened from the list"
      onClose={onClose}
      footer={
        <>
          {user.role_name !== 'admin' && (
            <button type="button" className="button is-danger" onClick={() => setAsking(true)}>
              Close account
            </button>
          )}
          <Link href={`/profile/${user.user_id}`} className="button">
            Open profile
          </Link>
        </>
      }
    >
      <Person user={user} />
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
      {asking && <CloseAccount user={user} onDone={onClose} onClose={() => setAsking(false)} />}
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
          { title: 'Role', width: 14, cell: (u) => (u.closed_at ? <Label text="Closed" tone="red" /> : roleLabel(u.role_name)) },
          { title: 'Faculty', width: 24, wide: true, cell: (u) => u.faculty?.faculty_name ?? 'Not chosen' },
          { title: 'Joined', width: 14, wide: true, cell: (u) => monthOf(u.created_at) },
        ]}
      />
      {open && <UserSheet user={open} onClose={() => setOpen(undefined)} />}
    </>
  );
}

'use client';

import { useParams } from 'next/navigation';
import { Page } from '@/components/layout/Page';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useProfile } from '@/hooks/useProfile';
import { useUsernameHistory } from '@/hooks/useUsernameHistory';
import { parseTime } from '@/lib/utils';

const day = (time: string) => parseTime(time).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });

/** Helps to see whether an account is who it says it is. */
export default function AboutAccountPage() {
  const userId = Number(useParams<{ userId: string }>().userId);
  const { data: user, isError, refetch } = useProfile(userId);
  const { data: history } = useUsernameHistory(userId);

  return (
    <Page title="About this account" back={`/profile/${userId}`}>
      {isError ? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this account">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      ) : !user ? (
        <div role="status" aria-label="Loading account" className="account-facts">
          <span className="bone" style={{ height: 120 }} />
        </div>
      ) : (
        <dl className="account-facts">
          <dt>Account</dt>
          <dd>{user.username}</dd>
          {user.faculty && (
            <>
              <dt>Faculty</dt>
              <dd>{user.faculty.faculty_name}</dd>
            </>
          )}
          {user.faculty_location && (
            <>
              <dt>Campus</dt>
              <dd>{user.faculty_location.name}</dd>
            </>
          )}
          {user.created_at && (
            <>
              <dt>Joined</dt>
              <dd>{day(user.created_at)}</dd>
            </>
          )}
          {history && (
            <>
              <dt>Earlier usernames</dt>
              <dd>
                {history.count === 0
                  ? 'None'
                  : history.changes.map((change) => (
                      <p key={change.changed_at}>
                        {change.old_username || 'Not recorded'}, until {day(change.changed_at)}
                      </p>
                    ))}
              </dd>
            </>
          )}
        </dl>
      )}
    </Page>
  );
}

'use client';

import { useEffect, useMemo, useState } from 'react';
import { useTrendingUsers } from '@/hooks/useTrendingUsers';
import { LeaderboardPodium } from '@/components/leaderboard/LeaderboardPodium';
import { LeaderboardRow } from '@/components/leaderboard/LeaderboardRow';
import { UserStatsModal } from '@/components/leaderboard/UserStatsModal';
import { RefreshCountdown } from '@/components/leaderboard/RefreshCountdown';
import { LeaderboardTabs, type LeaderboardTab } from '@/components/leaderboard/LeaderboardTabs';
import { YourStats } from '@/components/leaderboard/YourStats';

export default function LeaderboardPage() {
  const [activeTab, setActiveTab] = useState<LeaderboardTab>('trending');

  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    // eslint-disable-next-line react-hooks/set-state-in-effect
    if (params.get('tab') === 'stats') setActiveTab('stats');
  }, []);

  const [selectedUserId, setSelectedUserId] = useState<number | null>(null);
  const { data, isLoading, isError } = useTrendingUsers(1, 20);

  const users = useMemo(() => data?.data ?? [], [data]);
  const top3 = users.slice(0, 3);

  const userById = useMemo(() => {
    const map = new Map<number, { user: typeof users[number]; rank: number }>();
    users.forEach((u, i) => map.set(u.userId, { user: u, rank: i + 1 }));
    return map;
  }, [users]);

  const selected = selectedUserId !== null ? userById.get(selectedUserId) : undefined;

  const setTab = (tab: LeaderboardTab) => {
    setActiveTab(tab);
    if (typeof window === 'undefined') return;
    const next = new URLSearchParams(window.location.search);
    if (tab === 'trending') next.delete('tab');
    else next.set('tab', tab);
    const qs = next.toString();
    window.history.replaceState(null, '', qs ? `?${qs}` : window.location.pathname);
  };

  return (
    <div style={{ padding: '24px 24px 80px', display: 'flex', flexDirection: 'column', gap: 20 }}>
      <header
        style={{
          display: 'flex',
          alignItems: 'flex-end',
          justifyContent: 'space-between',
          gap: 12,
        }}
      >
        <div>
          <h1
            style={{
              fontSize: 26,
              fontWeight: 800,
              color: 'var(--text)',
              letterSpacing: '-0.02em',
            }}
          >
            Leaderboard
          </h1>
          <p style={{ marginTop: 4, fontSize: 13, color: 'var(--ter)' }}>
            Top contributors ranked by weekly engagement
          </p>
        </div>
        <div
          style={{
            display: 'flex',
            gap: 8,
            alignItems: 'center',
            flexWrap: 'wrap',
            justifyContent: 'flex-end',
          }}
        >
          <RefreshCountdown refreshAt={data?.meta.refreshAt} />
          <span
            style={{
              padding: '6px 14px',
              borderRadius: 8,
              background: 'var(--text)',
              color: 'var(--bg)',
              fontSize: 12,
              fontWeight: 700,
              letterSpacing: '0.02em',
            }}
          >
            This Week
          </span>
        </div>
      </header>

      <LeaderboardTabs activeTab={activeTab} onTabChange={setTab} />

      {activeTab === 'trending' && (
        <>
          {isLoading && (
            <div
              style={{
                padding: 48,
                textAlign: 'center',
                color: 'var(--ter)',
                fontSize: 14,
                background: 'var(--raise)',
                border: '1px solid var(--line)',
                borderRadius: 16,
              }}
            >
              Loading leaderboard…
            </div>
          )}

          {isError && !isLoading && (
            <div
              style={{
                padding: 48,
                textAlign: 'center',
                color: 'var(--danger)',
                fontSize: 14,
                background: 'var(--raise)',
                border: '1px solid var(--line)',
                borderRadius: 16,
              }}
            >
              Failed to load leaderboard. Try again later.
            </div>
          )}

          {!isLoading && !isError && users.length === 0 && (
            <div
              style={{
                padding: 48,
                textAlign: 'center',
                color: 'var(--ter)',
                fontSize: 14,
                background: 'var(--raise)',
                border: '1px solid var(--line)',
                borderRadius: 16,
              }}
            >
              No trending users this week. Be the first to post or engage.
            </div>
          )}

          {!isLoading && users.length > 0 && (
            <>
              <LeaderboardPodium top3={top3} onSelect={setSelectedUserId} />

              <div
                style={{
                  background: 'var(--raise)',
                  border: '1px solid var(--line)',
                  borderRadius: 16,
                  overflow: 'hidden',
                }}
              >
                <div
                  style={{
                    padding: '14px 16px',
                    borderBottom: '1px solid var(--line)',
                    fontWeight: 700,
                    fontSize: 14,
                    color: 'var(--text)',
                  }}
                >
                  All ranks
                </div>
                {users.map((user, i) => (
                  <LeaderboardRow
                    key={user.userId}
                    rank={i + 1}
                    user={user}
                    highlighted={i === 0}
                    isLast={i === users.length - 1}
                    onSelect={setSelectedUserId}
                  />
                ))}
              </div>
            </>
          )}
        </>
      )}

      {activeTab === 'stats' && <YourStats />}

      {selected && (
        <UserStatsModal
          user={selected.user}
          rank={selected.rank}
          onClose={() => setSelectedUserId(null)}
        />
      )}
    </div>
  );
}

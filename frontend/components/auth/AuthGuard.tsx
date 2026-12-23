'use client';

import { useEffect, useState, type ReactNode } from 'react';
import { useRouter } from 'next/navigation';
import { useQueryClient } from '@tanstack/react-query';
import { useAuthStore } from '@/stores/authStore';
import { renewSession } from '@/lib/auth/session';

interface AuthGuardProps {
  children: ReactNode;
}

const RETRY_MS = [400, 800, 1600, 3200, 5000];

export function AuthGuard({ children }: AuthGuardProps) {
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const initialized = useAuthStore((s) => s.initialized);
  const router = useRouter();
  const queryClient = useQueryClient();
  const [offline, setOffline] = useState(false);

  // Weak internet never signs anyone out: keep trying until the server answers.
  useEffect(() => {
    if (useAuthStore.getState().token) {
      useAuthStore.getState().setInitialized(true);
      return;
    }
    let cancelled = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const attempt = async (tries: number) => {
      const result = await renewSession();
      if (cancelled || result.status !== 'transient') return;
      if (tries >= 2) setOffline(true);
      const wait = result.retryAfterMs ?? RETRY_MS[Math.min(tries, RETRY_MS.length - 1)];
      timer = setTimeout(() => void attempt(tries + 1), wait);
    };
    void attempt(0);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, []);

  useEffect(() => {
    if (initialized && !isAuthenticated) {
      queryClient.clear();
      router.replace('/login');
    }
  }, [initialized, isAuthenticated, queryClient, router]);

  if (!initialized || !isAuthenticated) {
    return (
      <div
        style={{
          minHeight: '100vh',
          background: 'var(--bg)',
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
        }}
      >
        <div
          style={{
            width: 32,
            height: 32,
            borderRadius: '50%',
            border: '2px solid var(--border)',
            borderTopColor: 'var(--accent)',
            animation: 'spin 0.7s linear infinite',
          }}
        />
        {offline && (
          <p role="status" style={{ marginTop: 16, fontSize: 15, color: 'var(--text-secondary)' }}>
            Couldn&apos;t connect. Trying again.
          </p>
        )}
        <style>{`@keyframes spin { to { transform: rotate(360deg); } }`}</style>
      </div>
    );
  }

  return <>{children}</>;
}

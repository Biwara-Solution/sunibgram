'use client';

import { keepPreviousData, useMutation, useQuery, useQueryClient, type UseQueryResult } from '@tanstack/react-query';
import { useSearchParams } from 'next/navigation';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import type { AdminPage, ListView } from '@/lib/services/admin';
import { useAuthStore } from '@/stores/authStore';

export function useAdminQuery<T>(key: unknown[], get: (token: string) => Promise<T>) {
  const token = useAuthStore((s) => s.token);
  return useQuery({ queryKey: ['admin', ...key], queryFn: () => get(token!), enabled: !!token });
}

export interface AdminList<T> {
  view: ListView;
  show: (next: Partial<Record<keyof ListView, string>>) => void;
  query: UseQueryResult<AdminPage<T>>;
}

/** Search, filter and page live in the address, so Back and a shared link show the same rows. */
function useView(): Pick<AdminList<never>, 'view' | 'show'> {
  const params = useSearchParams();
  return {
    view: {
      q: params.get('q') ?? '',
      filter: params.get('filter') ?? '',
      page: Math.max(1, Math.floor(Number(params.get('page'))) || 1),
    },
    show: (next) => {
      const search = new URLSearchParams(window.location.search);
      search.delete('page');
      for (const [name, value] of Object.entries(next)) {
        if (value) search.set(name, value);
        else search.delete(name);
      }
      window.history.replaceState(null, '', search.size ? `?${search}` : window.location.pathname);
    },
  };
}

/** A list that the server searches and cuts into pages. */
export function useAdminList<T>(name: string, get: (view: ListView, token: string) => Promise<AdminPage<T>>): AdminList<T> {
  const token = useAuthStore((s) => s.token);
  const { view, show } = useView();
  const query = useQuery({
    queryKey: ['admin', name, view],
    queryFn: () => get(view, token!),
    enabled: !!token,
    placeholderData: keepPreviousData,
  });
  return { view, show, query };
}

/** A short list that comes as a whole. The search happens here. */
export function useAdminNames<T>(name: string, get: (token: string) => Promise<T[]>, words: (row: T) => string): AdminList<T> {
  const token = useAuthStore((s) => s.token);
  const { view, show } = useView();
  const query = useQuery({
    queryKey: ['admin', name],
    queryFn: () => get(token!),
    enabled: !!token,
    select: (all): AdminPage<T> => {
      const data = all.filter((row) => words(row).toLowerCase().includes(view.q.toLowerCase()));
      return { data, meta: { total: data.length, page: 1, limit: data.length } };
    },
  });
  return { view, show, query };
}

/**
 * Changes something and reads everything again, because the pages of students show it too.
 * A failure stays on the screen with a way to repeat it. A window shows its own failure: `quiet`.
 */
export function useAdminAction<V>(action: (value: V, token: string) => Promise<unknown>, { quiet = false } = {}) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const mutation = useMutation({
    mutationFn: (value: V) => action(value, token!),
    onSettled: () => queryClient.invalidateQueries(),
    onError: (error, value) => {
      if (quiet) return;
      toast(errorText(error, "Couldn't save. Try again."), {
        duration: Infinity,
        closeButton: true,
        action: { label: 'Retry', onClick: () => mutation.mutate(value) },
      });
    },
  });
  return mutation;
}

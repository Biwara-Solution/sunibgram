import {
  createMutation,
  createQuery,
  keepPreviousData,
  useQueryClient,
  type CreateQueryResult,
} from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { goto } from '$app/navigation';
import { page } from '$app/state';
import { errorText } from '#lib/platform/errors/errorText.ts';
import type { AdminPage, ListView } from './lists.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export function useAdminQuery<T>(key: () => unknown[], get: (token: string) => Promise<T>) {
  return createQuery(() => ({ queryKey: ['admin', ...key()], queryFn: () => get(auth.token!), enabled: !!auth.token }));
}

export interface AdminList<T> {
  readonly view: ListView;
  show: (next: Partial<Record<keyof ListView, string>>) => void;
  query: CreateQueryResult<AdminPage<T>>;
}

/** Search, filter and page live in the address, so Back and a shared link show the same rows. */
function readView(): ListView {
  const params = page.url.searchParams;
  return {
    q: params.get('q') ?? '',
    filter: params.get('filter') ?? '',
    page: Math.max(1, Math.floor(Number(params.get('page'))) || 1),
  };
}

function show(next: Partial<Record<keyof ListView, string>>) {
   
  const search = new URLSearchParams(window.location.search);
  search.delete('page');
  for (const [name, value] of Object.entries(next)) {
    if (value) search.set(name, value);
    else search.delete(name);
  }
  void goto(search.size ? `?${search}` : window.location.pathname, { replace: true, reset: false });
}

/** A list that the server searches and cuts into pages. */
export function useAdminList<T>(name: string, get: (view: ListView, token: string) => Promise<AdminPage<T>>): AdminList<T> {
  const view = $derived(readView());
  const query = createQuery(() => {
    const shown = view;
    return {
      queryKey: ['admin', name, shown],
      queryFn: () => get(shown, auth.token!),
      enabled: !!auth.token,
      placeholderData: keepPreviousData,
    };
  });
  return {
    get view() {
      return view;
    },
    show,
    query,
  };
}

/** A short list that comes as a whole. The search happens here. */
export function useAdminNames<T>(name: string, get: (token: string) => Promise<T[]>, words: (row: T) => string): AdminList<T> {
  const view = $derived(readView());
  const query = createQuery(() => {
    // Read here, not in `select`, so a new search makes new options.
    const q = view.q.toLowerCase();
    return {
      queryKey: ['admin', name],
      queryFn: () => get(auth.token!),
      enabled: !!auth.token,
      select: (all: T[]): AdminPage<T> => {
        const data = all.filter((row) => words(row).toLowerCase().includes(q));
        return { data, meta: { total: data.length, page: 1, limit: data.length } };
      },
    };
  });
  return {
    get view() {
      return view;
    },
    show,
    query,
  };
}

/**
 * Changes something and reads everything again, because the pages of students show it too.
 * A failure stays on the screen with a way to repeat it. A window shows its own failure: `quiet`.
 */
export function useAdminAction<V>(action: (value: V, token: string) => Promise<unknown>, { quiet = false } = {}) {
  const queryClient = useQueryClient();
  const mutation = createMutation(() => ({
    mutationFn: (value: V) => action(value, auth.token!),
    onSettled: () => queryClient.invalidateQueries(),
    onError: (error: Error, value: V) => {
      if (quiet) return;
      toast(errorText(error, "Couldn't save. Try again."), {
        duration: Infinity,
        closeButton: true,
        action: { label: 'Retry', onClick: () => mutation.mutate(value) },
      });
    },
  }));
  return mutation;
}

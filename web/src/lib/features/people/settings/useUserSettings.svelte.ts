import { useQueryClient, createQuery, createMutation } from '@tanstack/svelte-query';
import {
  getMyUserSettings,
  updateMyUserSettings,
  updateMyUserTheme,
  type UserSettings,
  type UserTheme,
} from './userSettings.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';

/** The script in app.html reads it before the first paint. */
export const THEME_STORAGE_KEY = 'sunibgram-theme';

export function useUserSettings() {
  return createQuery<UserSettings>(() => ({
    queryKey: ['user-settings', 'me'],
    queryFn: () => getMyUserSettings(auth.token!),
    enabled: !!auth.token,
    staleTime: 60_000,
  }));
}

export function useUpdateUserSettings() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (params: { is_private: boolean }) => updateMyUserSettings(params, auth.token!),
    onMutate: async (params) => {
      await queryClient.cancelQueries({ queryKey: ['user-settings', 'me'] });
      const previous = queryClient.getQueryData<UserSettings>(['user-settings', 'me']);
      if (previous) {
        queryClient.setQueryData<UserSettings>(['user-settings', 'me'], {
          ...previous,
          is_private: params.is_private,
        });
      }
      return { previous };
    },
    onError: (_err, _params, ctx) => {
      if (ctx?.previous) {
        queryClient.setQueryData(['user-settings', 'me'], ctx.previous);
      }
    },
    onSettled: () => {
      void queryClient.invalidateQueries({ queryKey: ['user-settings', 'me'] });
    },
  }));
}

export function useUpdateUserTheme() {
  const queryClient = useQueryClient();
  const mutation = createMutation(() => ({
    mutationFn: (params: { user_theme: UserTheme }) => updateMyUserTheme(params, auth.token!),
    onMutate: async (params) => {
      await queryClient.cancelQueries({ queryKey: ['user-settings', 'me'] });
      const previous = queryClient.getQueryData<UserSettings>(['user-settings', 'me']);
      if (previous) {
        queryClient.setQueryData<UserSettings>(['user-settings', 'me'], {
          ...previous,
          user_theme: params.user_theme,
        });
      }
      return { previous };
    },
    onError: (error, params, ctx) => {
      if (ctx?.previous) {
        queryClient.setQueryData(['user-settings', 'me'], ctx.previous);
      }
      toastError(error, "Couldn't save the theme.", () => mutation.mutate(params));
    },
    onSettled: () => {
      void queryClient.invalidateQueries({ queryKey: ['user-settings', 'me'] });
    },
  }));
  return mutation;
}

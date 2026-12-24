<script lang="ts">
  import { createMutation } from '@tanstack/svelte-query';
  import { toast } from 'svelte-sonner';
  import { ApiError, isCode } from '#lib/platform/api/api.ts';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { problemProps } from '#lib/ui/form/fieldProblem.ts';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useLogout } from '#lib/features/auth/logout/useLogout.svelte.ts';
  import { deleteAccount } from './api.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  let { onClose }: { onClose: () => void } = $props();
  const logout = useLogout();
  let field = $state<HTMLInputElement>();
  let problem = $state<string>();
  const wrong = (text: string) => {
    problem = text;
    field?.select();
    field?.focus();
  };
  const remove = createMutation(() => ({
    mutationFn: (password: string) => deleteAccount(password, auth.token ?? ''),
    onSuccess: async ({ delete_after }) => {
      await logout(true);
      const day = new Date(delete_after).toLocaleDateString('en-GB', {
        day: 'numeric',
        month: 'long',
        year: 'numeric',
      });
      toast(`Your account will be deleted on ${day}. Log in before then to keep it.`, { duration: 10_000 });
    },
    onError: (error) => {
      if (isCode(error, 'wrong_password')) wrong('This password is wrong.');
    },
  }));
  const failed = $derived(remove.isError && !problem);
  const tooMany = $derived(remove.error instanceof ApiError && remove.error.status === 429);
</script>

<Ask
  title="Delete your account?"
  text="Nobody can see your profile, posts and events from now on. After 30 days we delete them for good, with your messages and photos."
  ok={remove.isPending ? 'Deleting' : 'Delete account'}
  danger
  error={failed
    ? tooMany
      ? 'Too many tries. Wait 10 minutes.'
      : errorText(remove.error, "Your account wasn't deleted. Try again.")
    : undefined}
  onOk={() => {
    if (remove.isPending || remove.isSuccess) return;
    const password = field?.value;
    if (!password) return wrong('Enter your password.');
    problem = undefined;
    remove.mutate(password);
  }}
  {onClose}
>
  <p>Events that people joined are cancelled now. They stay cancelled even if you come back.</p>
  <label class="field">
    Password
    <input
      bind:this={field}
      type="password"
      autocomplete="current-password"
      data-autofocus
      {...problemProps('delete-problem', problem)}
    />
    <FieldProblem id="delete-problem" text={problem} />
  </label>
</Ask>

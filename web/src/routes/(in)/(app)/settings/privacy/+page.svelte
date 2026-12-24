<script lang="ts">
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Loaded from '#lib/features/people/settings/Loaded.svelte';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Switch from '#lib/ui/form/Switch.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useUpdateUserSettings, useUserSettings } from '#lib/features/people/settings/useUserSettings.svelte.ts';

  const settings = useUserSettings();
  const save = useUpdateUserSettings();
  let asking = $state<'private' | 'public'>();
</script>

<Page title="Privacy" tabTitle="Your privacy" back="/settings">
  <Loaded query={settings}>
    {#snippet children({ is_private })}
      <div class="setting-row">
        <span> <b>Private account</b>Only followers you accept see your posts. People who follow you now stay.</span>
        <Switch
          label="Private account"
          checked={is_private}
          onChange={(on) => {
            save.reset();
            asking = on ? 'private' : 'public';
          }}
        />
      </div>
    {/snippet}
  </Loaded>
  {#if asking}
    <Ask
      title={`Make your account ${asking}?`}
      text={asking === 'private'
        ? 'New followers need your OK. Your posts leave For you and Search for everyone else.'
        : 'Every student can see your posts, the older ones too. People who asked to follow you become followers.'}
      ok={`Make ${asking}`}
      busy={save.isPending}
      error={save.isError ? errorText(save.error, 'Not saved. Try again.') : undefined}
      onOk={() => save.mutate({ is_private: asking === 'private' }, { onSuccess: () => (asking = undefined) })}
      onClose={() => (asking = undefined)}
    />
  {/if}
</Page>

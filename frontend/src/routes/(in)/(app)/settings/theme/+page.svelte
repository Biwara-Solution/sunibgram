<script lang="ts" module>
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Loaded from '#lib/features/people/settings/Loaded.svelte';
  import { useUpdateUserTheme, useUserSettings } from '#lib/features/people/settings/useUserSettings.svelte.ts';
  import type { UserTheme } from '#lib/features/people/settings/userSettings.ts';

  const THEMES: { value: UserTheme; label: string; text?: string }[] = [
    { value: 'system', label: 'Same as your device', text: 'Changes when your phone or laptop does' },
    { value: 'white', label: 'Light' },
    { value: 'black', label: 'Dark' },
  ];
</script>

<script lang="ts">
  const settings = useUserSettings();
  const updateUserThemeResult = useUpdateUserTheme();
  const { mutate } = $derived(updateUserThemeResult);
  const choose = (user_theme: UserTheme) => mutate({ user_theme });
</script>

<Page title="Theme" back="/settings">
  <Loaded query={settings}>
    {#snippet children({ user_theme })}
      <fieldset class="choices">
        <legend class="sr-only">Theme</legend>
        {#each THEMES as { value, label, text } (value)}
          <label class="choice setting-row">
            <span>
              <b>{label}</b>
              {text}
            </span>
            <input type="radio" name="theme" checked={user_theme === value} onchange={() => choose(value)} />
          </label>
        {/each}
      </fieldset>
    {/snippet}
  </Loaded>
</Page>

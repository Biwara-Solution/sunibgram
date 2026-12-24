<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { useUpdateUserTheme, useUserSettings } from '#lib/hooks/useUserSettings.svelte.ts';

  const settings = useUserSettings();
  const theme = $derived(settings.data?.user_theme);
  const deviceIsDark = new MediaQuery('(prefers-color-scheme: dark)');
  const update = useUpdateUserTheme();
  const isDark = $derived(theme === 'black' || (theme !== 'white' && deviceIsDark.current));
</script>

<button
  type="button"
  class="icon-button"
  aria-label={isDark ? 'Use the light theme' : 'Use the dark theme'}
  onclick={() => update.mutate({ user_theme: isDark ? 'white' : 'black' })}
>
  {#if isDark}
    <Icon name="Sun" size={18} />
  {:else}
    <Icon name="Moon" size={18} />
  {/if}
</button>

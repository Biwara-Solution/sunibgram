<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import { THEME_STORAGE_KEY, useUserSettings } from '#lib/hooks/useUserSettings.svelte.ts';

  /** Puts the chosen theme on the page. "system" follows the device, also when the device changes. */
  const settings = useUserSettings();
  const theme = $derived(settings.data?.user_theme);
  const deviceIsDark = new MediaQuery('(prefers-color-scheme: dark)');

  $effect(() => {
    let choice: string | null | undefined = theme;
    try {
      // The script in app.html reads this before the first paint of the next visit.
      if (theme) localStorage.setItem(THEME_STORAGE_KEY, theme);
      choice ??= localStorage.getItem(THEME_STORAGE_KEY);
    } catch {
      // Private windows can refuse storage. The theme still works for this visit.
    }
    document.documentElement.dataset.theme =
      choice === 'black' || choice === 'white' ? choice : deviceIsDark.current ? 'black' : 'white';
  });
</script>

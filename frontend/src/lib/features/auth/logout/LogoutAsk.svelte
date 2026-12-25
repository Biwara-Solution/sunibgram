<script lang="ts">
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { useLogout } from './useLogout.svelte.ts';

  let { onClose }: { onClose: () => void } = $props();
  const logout = useLogout();
  let busy = $state(false);
</script>

<Ask
  title="Log out on this device?"
  text="You need your password to log in again."
  ok="Log out"
  {busy}
  onOk={() => {
    busy = true;
    void logout();
  }}
  {onClose}
/>

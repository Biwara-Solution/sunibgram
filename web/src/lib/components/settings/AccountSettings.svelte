<script lang="ts">
  import Page from '#lib/components/layout/Page.svelte';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';
  import AccountForm from './AccountForm.svelte';
  import DeleteAccount from './DeleteAccount.svelte';
  import Loaded from './Loaded.svelte';

  const profile = useMyProfile();
</script>

<Page title="Account" back="/settings">
  <Loaded query={profile}>
    {#snippet children(me)}
      <AccountForm profile={me} />
    {/snippet}
  </Loaded>
  <DeleteAccount />
</Page>
